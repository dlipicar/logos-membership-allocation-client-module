//! `membership_allocation_client_module`'s native Logos Core Rust SDK integration.
//!
//! Exports `logos_membership_allocation_client_module_MODULE_*` (including `_MODULE_async_api`)
//! and `logos_membership_allocation_client_module_CALL_*` directly from this `cdylib` via
//! `::logos_sdk`, executing blocking libp2p / allocation calls on a dedicated 4-worker blocking
//! lane with `DestroyPolicy::Detach` so stuck DHT lookups never block teardown.

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_client_module_types.rs"]
pub mod membership_allocation_client_module_types;

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_client_module_provider.rs"]
pub mod membership_allocation_client_module_provider;

#[allow(unsafe_code, warnings)]
#[path = "generated/membership_allocation_client_module_module.rs"]
pub mod membership_allocation_client_module_module;

/// Bridges exported C ABI symbols (including `_MODULE_async_api`) to `logos-sdk`'s confined runtime.
type Hooks = ::logos_sdk::async_provider::ConfinedHooks<
    membership_allocation_client_module_provider::ConfinedRuntime<AllocationClientAdapter>,
>;

use ::logos_sdk as sdk;
use membership_allocation_client_module_provider::ConfinedProvider;
use membership_allocation_client_module_types::configuration::membership_alloc::{
    Configuration, Configuration_LogLevel,
};
use membership_allocation_client_module_types::membership_alloc as t;
use sdk::async_provider::{ConfinedModuleInit, Invocation};
use sdk::consumer::RouteSet;
use sdk::failure::{ErrorCode, Failure};
use sdk::lanes::{DestroyPolicy, FullQueuePolicy, LaneConfig, LanePool, LaneSubmitError};
use sdk::typed::BoundedText;
use serde_json::{json, Value};
use std::cell::Cell;
use std::future::Future;
use std::io::Write;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

const BLOCKING_WORKERS: usize = 4;
const QUEUE_BOUND: usize = 64;
const MAX_ERROR_LEN: u64 = 1024;

// -- logging ----------------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum LogLevel {
    Debug = 0,
    Info = 1,
    Warn = 2,
    Error = 3,
}

impl LogLevel {
    fn from_config(cfg: &Configuration_LogLevel) -> Self {
        match cfg {
            Configuration_LogLevel::Arm0 => Self::Info,
            Configuration_LogLevel::Arm1 => Self::Warn,
            Configuration_LogLevel::Arm2 => Self::Debug,
            Configuration_LogLevel::Arm3 => Self::Error,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

static LOG_LEVEL: Mutex<LogLevel> = Mutex::new(LogLevel::Warn);

fn set_log_level(level: LogLevel) {
    *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner()) = level;
}

fn log_msg(level: LogLevel, msg: &str) {
    let cur = *LOG_LEVEL.lock().unwrap_or_else(|e| e.into_inner());
    if level < cur {
        return;
    }
    let line = format!("membership_allocation_client_module {}: {}\n", level.as_str(), msg);
    let _ = std::io::stderr().write_all(line.as_bytes());
}

// -- text & typed response helpers ------------------------------------------------------------

fn clip(text: &str, limit: usize) -> String {
    if text.len() <= limit {
        return text.to_owned();
    }
    let mut n = limit.saturating_sub(3);
    while n > 0 && !text.is_char_boundary(n) {
        n -= 1;
    }
    format!("{}...", &text[..n])
}

fn non_empty_bounded<const MAX: u64>(s: &str, fallback: &str) -> BoundedText<1, MAX> {
    let text = if s.is_empty() { fallback } else { s };
    BoundedText::<1, MAX>::new(clip(text, MAX as usize)).expect("clipped text fits bounds")
}

fn opt_bounded<const MAX: u64>(v: Option<&str>) -> Option<BoundedText<1, MAX>> {
    v.filter(|s| !s.is_empty())
        .map(|s| BoundedText::<1, MAX>::new(clip(s, MAX as usize)).expect("clipped text fits bounds"))
}

pub(crate) fn make_failure(kind: t::FailureKind, error: &str) -> t::Failure {
    t::Failure {
        kind,
        error: non_empty_bounded::<MAX_ERROR_LEN>(error, "allocation client failed"),
        reason: None,
        allocator_peer_id: None,
        discovered: None,
        unconfirmed: None,
        discovery: None,
    }
}

pub(crate) fn parse_failure(v: &Value) -> t::Failure {
    let kind = match v.get("kind").and_then(Value::as_str).unwrap_or("failed") {
        "invalid_request" => t::FailureKind::InvalidRequest,
        "auth_failed" => t::FailureKind::AuthFailed,
        "no_provider" => t::FailureKind::NoProvider,
        "refused" => t::FailureKind::Refused,
        "not_submitted" => t::FailureKind::NotSubmitted,
        "unconfirmed" => t::FailureKind::Unconfirmed,
        _ => t::FailureKind::Failed,
    };
    let error = non_empty_bounded::<MAX_ERROR_LEN>(
        v.get("error").and_then(Value::as_str).unwrap_or(""),
        "allocation client failed",
    );
    let reason = opt_bounded::<256>(v.get("reason").and_then(Value::as_str));
    let allocator_peer_id = opt_bounded::<128>(v.get("allocatorPeerId").and_then(Value::as_str));
    let discovered = v.get("discovered").and_then(Value::as_bool);
    let unconfirmed = v.get("unconfirmed").and_then(Value::as_bool);
    let discovery = match v.get("discovery").and_then(Value::as_str) {
        Some("unavailable") => Some(t::DiscoveryStatus::Unavailable),
        Some("not_joined") => Some(t::DiscoveryStatus::NotJoined),
        Some("none_advertising") => Some(t::DiscoveryStatus::NoneAdvertising),
        _ => None,
    };
    t::Failure {
        kind,
        error,
        reason,
        allocator_peer_id,
        discovered,
        unconfirmed,
        discovery,
    }
}

pub(crate) fn build_request_args_json(
    req: &t::RequestRequest,
    default_bootstrap_peers: &[String],
) -> Result<String, t::Failure> {
    let mut map = serde_json::Map::new();
    map.insert(
        "identityCommitment".into(),
        Value::String(hex::encode(req.identity_commitment)),
    );
    if let Some(cfg) = &req.config {
        map.insert("config".into(), Value::String(cfg.as_str().to_owned()));
    }
    if let Some(rate) = req.rate {
        map.insert("rate".into(), json!(rate));
    }
    if let Some(auth_type) = &req.auth_type {
        map.insert(
            "authType".into(),
            Value::String(auth_type.as_str().to_owned()),
        );
    }
    if let Some(payload) = &req.auth_payload {
        if !payload.as_bytes().is_empty() {
            map.insert(
                "authPayload".into(),
                Value::String(hex::encode(payload.as_bytes())),
            );
        }
    }
    if let Some(provider) = &req.auth_provider {
        map.insert(
            "authProvider".into(),
            Value::String(provider.as_str().to_owned()),
        );
    }
    if let Some(args_json) = &req.auth_args_json {
        let trimmed = args_json.as_str().trim();
        if !trimmed.is_empty() {
            let parsed: Value = serde_json::from_str(trimmed).map_err(|e| {
                make_failure(
                    t::FailureKind::InvalidRequest,
                    &format!("auth_args_json: {e}"),
                )
            })?;
            map.insert("authArgs".into(), parsed);
        }
    }
    if let Some(discover) = req.discover {
        map.insert("discover".into(), Value::Bool(discover));
    }
    if let Some(peer_id) = &req.allocator_peer_id {
        map.insert(
            "allocatorPeerId".into(),
            Value::String(peer_id.as_str().to_owned()),
        );
    }
    if let Some(multiaddr) = &req.allocator_multiaddr {
        map.insert(
            "allocatorMultiaddr".into(),
            Value::String(multiaddr.as_str().to_owned()),
        );
    }
    let peers: Vec<Value> = match &req.bootstrap_peers {
        Some(list) => list
            .iter()
            .map(|p| Value::String(p.as_str().to_owned()))
            .collect(),
        None => default_bootstrap_peers
            .iter()
            .map(|p| Value::String(p.clone()))
            .collect(),
    };
    if !peers.is_empty() {
        map.insert("bootstrapPeers".into(), Value::Array(peers));
    }
    Ok(Value::Object(map).to_string())
}

pub(crate) fn build_discover_args_json(
    req: &t::DiscoverRequest,
    default_bootstrap_peers: &[String],
) -> String {
    let mut map = serde_json::Map::new();
    map.insert(
        "config".into(),
        Value::String(req.config.as_str().to_owned()),
    );
    if let Some(auth_type) = &req.auth_type {
        map.insert(
            "authType".into(),
            Value::String(auth_type.as_str().to_owned()),
        );
    }
    let peers: Vec<Value> = match &req.bootstrap_peers {
        Some(list) => list
            .iter()
            .map(|p| Value::String(p.as_str().to_owned()))
            .collect(),
        None => default_bootstrap_peers
            .iter()
            .map(|p| Value::String(p.clone()))
            .collect(),
    };
    if !peers.is_empty() {
        map.insert("bootstrapPeers".into(), Value::Array(peers));
    }
    Value::Object(map).to_string()
}

pub(crate) fn convert_request_result(
    res: Result<Value, Value>,
    fallback_commitment: [u8; 32],
) -> t::RequestResponse {
    match res {
        Ok(v) => {
            let leaf_index = v.get("leaf_index").and_then(Value::as_u64).unwrap_or(0);
            let id_commitment = v
                .get("id_commitment")
                .and_then(Value::as_str)
                .and_then(|s| hex::decode(s.trim_start_matches("0x")).ok())
                .and_then(|b| <[u8; 32]>::try_from(b).ok())
                .unwrap_or(fallback_commitment);
            let Some(config_account) =
                opt_bounded::<256>(v.get("config_account").and_then(Value::as_str))
            else {
                return t::RequestResponse::Failed(t::RequestResponse_Failed {
                    failure: make_failure(t::FailureKind::Failed, "grant missing config_account"),
                });
            };
            let Some(allocator_peer_id) =
                opt_bounded::<128>(v.get("allocatorPeerId").and_then(Value::as_str))
                    .map(t::PeerIdStr)
            else {
                return t::RequestResponse::Failed(t::RequestResponse_Failed {
                    failure: make_failure(
                        t::FailureKind::Failed,
                        "grant missing allocatorPeerId",
                    ),
                });
            };
            let discovered = v
                .get("discovered")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            let tx_hash = opt_bounded::<256>(v.get("tx_hash").and_then(Value::as_str));
            t::RequestResponse::Granted(t::RequestResponse_Granted {
                leaf_index,
                id_commitment,
                config_account,
                allocator_peer_id,
                discovered,
                tx_hash,
            })
        }
        Err(v) => t::RequestResponse::Failed(t::RequestResponse_Failed {
            failure: parse_failure(&v),
        }),
    }
}

pub(crate) fn convert_discover_result(res: Result<Value, Value>) -> t::DiscoverResponse {
    match res {
        Ok(v) => {
            let service_id = non_empty_bounded::<256>(
                v.get("serviceId").and_then(Value::as_str).unwrap_or(""),
                membership_allocation_action::CODEC,
            );
            let mut candidates = Vec::new();
            if let Some(arr) = v.get("candidates").and_then(Value::as_array) {
                for item in arr {
                    let Some(peer_id) = opt_bounded::<128>(
                        item.get("peerId").and_then(Value::as_str),
                    )
                    .map(t::PeerIdStr) else {
                        continue;
                    };
                    let addrs = item
                        .get("addrs")
                        .and_then(Value::as_array)
                        .map(|xs| {
                            xs.iter()
                                .filter_map(Value::as_str)
                                .filter_map(|a| opt_bounded::<256>(Some(a)).map(t::Multiaddr))
                                .collect()
                        })
                        .unwrap_or_default();
                    candidates.push(t::Candidate { peer_id, addrs });
                }
            }
            let joined = v.get("joined").and_then(Value::as_bool).unwrap_or(false);
            let peers = v
                .get("peers")
                .and_then(Value::as_u64)
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or(0);
            let lookup_error = opt_bounded::<1024>(v.get("lookupError").and_then(Value::as_str));
            t::DiscoverResponse::Ok(t::DiscoverResponse_Ok {
                service_id,
                candidates,
                joined,
                peers,
                lookup_error,
            })
        }
        Err(v) => t::DiscoverResponse::Failed(t::DiscoverResponse_Failed {
            failure: parse_failure(&v),
        }),
    }
}

pub(crate) fn convert_peer_id_result(res: Result<Value, Value>) -> t::PeerIdResponse {
    match res {
        Ok(v) => match opt_bounded::<128>(v.get("peerId").and_then(Value::as_str)) {
            Some(peer_id) => t::PeerIdResponse::Ok(t::PeerIdResponse_Ok {
                peer_id: t::PeerIdStr(peer_id),
            }),
            None => t::PeerIdResponse::Failed(t::PeerIdResponse_Failed {
                failure: make_failure(t::FailureKind::Failed, "peerInfo carried no peerId"),
            }),
        },
        Err(v) => t::PeerIdResponse::Failed(t::PeerIdResponse_Failed {
            failure: parse_failure(&v),
        }),
    }
}

// -- blocking lane future ---------------------------------------------------------------------

struct OneshotState<T> {
    value: Option<T>,
    waker: Option<Waker>,
}

struct OneshotSlot<T> {
    state: Mutex<OneshotState<T>>,
}

impl<T> OneshotSlot<T> {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(OneshotState {
                value: None,
                waker: None,
            }),
        })
    }

    fn send(&self, val: T) {
        let waker = {
            let mut g = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if g.value.is_some() {
                return;
            }
            g.value = Some(val);
            g.waker.take()
        };
        if let Some(w) = waker {
            w.wake();
        }
    }
}

struct LaneFuture<T> {
    slot: Arc<OneshotSlot<Result<T, Failure>>>,
    inv: Invocation,
    cancelled_fut: Pin<Box<dyn Future<Output = ()> + 'static>>,
    method: &'static str,
    cancel_on_drop: Option<Box<dyn FnOnce()>>,
}

impl<T> Future for LaneFuture<T> {
    type Output = Result<T, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        if this.inv.is_cancelled() || this.cancelled_fut.as_mut().poll(cx).is_ready() {
            if let Some(c) = this.cancel_on_drop.take() {
                c();
            }
            if this.inv.is_teardown_cancelled() {
                return Poll::Ready(Err(Failure::new(
                    ErrorCode::NotReady,
                    "the module was destroyed",
                )));
            }
            return Poll::Ready(Err(Failure::new(
                ErrorCode::Cancelled,
                format!("{} was cancelled", this.method),
            )));
        }
        let mut g = this.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            this.cancel_on_drop = None;
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

// -- ConfinedProvider adapter -----------------------------------------------------------------

struct AllocationClientAdapter {
    default_bootstrap_peers: Vec<String>,
    destroying: Rc<Cell<bool>>,
    closed: Arc<AtomicBool>,
    lane: Arc<LanePool>,
    route_set: Arc<RouteSet>,
    _dispatcher_guard: crate::lp_bridge::DispatcherGuard,
}

impl AllocationClientAdapter {
    fn invoke_blocking<R: Send + 'static>(
        &self,
        inv: Invocation,
        meth: &'static str,
        work: Box<dyn FnOnce() -> R + Send + 'static>,
    ) -> Pin<Box<dyn Future<Output = Result<R, Failure>> + 'static>> {
        let destroying = self.destroying.get();
        let closed = Arc::clone(&self.closed);
        let lane = Arc::clone(&self.lane);
        Box::pin(async move {
            if destroying || closed.load(Ordering::SeqCst) {
                return Err(Failure::new(
                    ErrorCode::NotReady,
                    "membership_allocation_client_module is stopping",
                ));
            }
            let slot: Arc<OneshotSlot<Result<R, Failure>>> = OneshotSlot::new();
            let slot_run = Arc::clone(&slot);
            let slot_abort = Arc::clone(&slot);
            let job_id = lane.alloc_job_id();
            let lane_for_cancel = Arc::clone(&lane);
            let inv_for_check = inv.clone();
            let closed_run = Arc::clone(&closed);
            let submit_res = lane.submit(
                job_id,
                meth,
                &move || inv_for_check.is_cancelled(),
                None,
                Box::new(move || {
                    if closed_run.load(Ordering::SeqCst) {
                        slot_run.send(Err(Failure::new(
                            ErrorCode::NotReady,
                            "membership_allocation_client_module is stopping",
                        )));
                        return;
                    }
                    let res = work();
                    if closed_run.load(Ordering::SeqCst) {
                        return;
                    }
                    slot_run.send(Ok(res));
                }),
                Box::new(move |f| {
                    slot_abort.send(Err(f));
                }),
            );
            match submit_res {
                Ok(()) => {}
                Err(LaneSubmitError::Closed) => {
                    return Err(Failure::new(
                        ErrorCode::NotReady,
                        "membership_allocation_client_module is stopping",
                    ));
                }
                Err(LaneSubmitError::Cancelled) => {
                    return Err(Failure::new(
                        ErrorCode::Cancelled,
                        format!("{meth} was cancelled"),
                    ));
                }
                Err(e) => return Err(e.into_failure()),
            }
            let cancel_on_drop: Box<dyn FnOnce()> = Box::new(move || {
                let _ = lane_for_cancel.cancel_queued(job_id);
            });
            let cancelled_fut = Box::pin(inv.cancelled());
            LaneFuture {
                slot,
                inv,
                cancelled_fut,
                method: meth,
                cancel_on_drop: Some(cancel_on_drop),
            }
            .await
        })
    }
}

fn validate_bootstrap_peers(peers: &[BoundedText<1, 256>]) -> Result<Vec<String>, Failure> {
    let mut out = Vec::with_capacity(peers.len());
    for p in peers {
        let trimmed = p.as_str().trim();
        if trimmed.is_empty() {
            return Err(Failure::new(
                ErrorCode::InvalidParams,
                "default_bootstrap_peers contains an empty entry",
            ));
        }
        let valid = trimmed
            .rsplit_once("/p2p/")
            .is_some_and(|(addr, id)| !addr.is_empty() && !id.is_empty() && !id.contains('/'));
        if !valid {
            return Err(Failure::new(
                ErrorCode::InvalidParams,
                format!("default_bootstrap_peers entry is not a /p2p/ multiaddr: {trimmed}"),
            ));
        }
        out.push(trimmed.to_owned());
    }
    Ok(out)
}

/// Gives the SDK's panic hook the whole library (MODULE-KIT §6). The crate aborts on a panic
/// (Cargo.toml), so the hook is the only code that runs for one: from the first call on, no panic
/// of this library prints its message, on any thread.
fn quiet_panics() {
    sdk::panic::reinstall_panic_hook(sdk::panic::HookScope::WholeLibrary);
}

impl ConfinedProvider for AllocationClientAdapter {
    fn init(init: ConfinedModuleInit, config: Configuration) -> Result<Self, Failure> {
        // First: no dependency installs a hook of its own, so there is nothing to wait for.
        quiet_panics();
        let Some(state_dir) = init.state_dir.clone().filter(|d| !d.is_empty()) else {
            return Err(Failure::module(
                "membership_allocation_client_module needs a state directory",
            ));
        };
        let default_bootstrap_peers = match &config.default_bootstrap_peers {
            Some(list) => validate_bootstrap_peers(list)?,
            None => Vec::new(),
        };
        let level = config
            .log_level
            .as_ref()
            .map(LogLevel::from_config)
            .unwrap_or(LogLevel::Warn);
        set_log_level(level);

        let route_set = Arc::new(RouteSet::new_confined(&init.services)?);
        let dispatcher_guard =
            crate::lp_bridge::install_dispatcher(Arc::clone(&route_set), init.services.poster());

        // Set `paymaster_lp` owner thread to this module thread and install the persistent
        // libp2p node keeper backed by `init.state_dir` (never config or env vars).
        crate::lp::init(&[]);
        crate::node::install(&state_dir);

        // Blocking lane with `DestroyPolicy::Detach` so stuck nim-libp2p DHT walks never
        // block module teardown (declared exception, placement = "process").
        let lane = init.services.add_lane(LaneConfig {
            name: "mac-blocking".into(),
            workers: BLOCKING_WORKERS,
            queue_bound: QUEUE_BOUND,
            on_full: FullQueuePolicy::Wait,
            on_destroy: DestroyPolicy::Detach,
        })?;

        log_msg(
            LogLevel::Info,
            &format!(
                "initialized; state_dir={}, default_bootstrap_peers={}",
                state_dir,
                default_bootstrap_peers.len()
            ),
        );

        Ok(Self {
            default_bootstrap_peers,
            destroying: Rc::new(Cell::new(false)),
            closed: Arc::new(AtomicBool::new(false)),
            lane,
            route_set,
            _dispatcher_guard: dispatcher_guard,
        })
    }

    fn destroy(&self) {
        self.destroying.set(true);
        self.closed.store(true, Ordering::SeqCst);
        self.lane.close_and_join();
        self.route_set.close();
        log_msg(LogLevel::Info, "destroyed");
    }

    fn request(
        self: Rc<Self>,
        inv: Invocation,
        request: t::RequestRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::RequestResponse, Failure>> + 'static>> {
        // Ensure `paymaster_lp` creates the target client handle on the owner (module) thread
        // before handing execution to a blocking worker thread.
        if let Some(provider) = &request.auth_provider {
            let trimmed = provider.as_str().trim();
            if !trimmed.is_empty() {
                let _ = crate::lp::ensure_client(trimmed);
            }
        }
        let commitment = request.identity_commitment;
        let args_json = match build_request_args_json(&request, &self.default_bootstrap_peers) {
            Ok(s) => s,
            Err(failure) => {
                return Box::pin(async move {
                    Ok(t::RequestResponse::Failed(t::RequestResponse_Failed {
                        failure,
                    }))
                });
            }
        };
        self.invoke_blocking(
            inv,
            "request",
            Box::new(move || convert_request_result(crate::client::request(&args_json), commitment)),
        )
    }

    fn discover(
        self: Rc<Self>,
        inv: Invocation,
        request: t::DiscoverRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::DiscoverResponse, Failure>> + 'static>> {
        let args_json = build_discover_args_json(&request, &self.default_bootstrap_peers);
        self.invoke_blocking(
            inv,
            "discover",
            Box::new(move || convert_discover_result(crate::client::discover(&args_json))),
        )
    }

    fn peer_id(
        self: Rc<Self>,
        inv: Invocation,
        _request: t::PeerIdRequest,
    ) -> Pin<Box<dyn Future<Output = Result<t::PeerIdResponse, Failure>> + 'static>> {
        self.invoke_blocking(
            inv,
            "peer_id",
            Box::new(|| convert_peer_id_result(crate::client::peer_id())),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_typed_failures_preserving_all_fields() {
        let v = json!({
            "kind": "no_provider",
            "error": "no allocator found",
            "reason": "timeout",
            "allocatorPeerId": "16Uiu2Test",
            "discovered": true,
            "unconfirmed": false,
            "discovery": "none_advertising",
        });
        let f = parse_failure(&v);
        assert_eq!(f.kind, t::FailureKind::NoProvider);
        assert_eq!(f.error.as_str(), "no allocator found");
        assert_eq!(f.reason.as_ref().unwrap().as_str(), "timeout");
        assert_eq!(f.allocator_peer_id.as_ref().unwrap().as_str(), "16Uiu2Test");
        assert_eq!(f.discovered, Some(true));
        assert_eq!(f.unconfirmed, Some(false));
        assert_eq!(f.discovery, Some(t::DiscoveryStatus::NoneAdvertising));
    }

    #[test]
    fn request_args_json_uses_default_bootstrap_peers_when_omitted() {
        let mut commitment = [0xab; 32];
        commitment[31] = 0x0a;
        let req = t::RequestRequest {
            identity_commitment: commitment,
            config: Some(BoundedText::<0, 256>::new("dd".repeat(32)).unwrap()),
            rate: Some(100),
            auth_type: None,
            auth_payload: None,
            auth_provider: None,
            auth_args_json: None,
            discover: Some(true),
            allocator_peer_id: None,
            allocator_multiaddr: None,
            bootstrap_peers: None,
        };
        let defaults = vec!["/ip4/127.0.0.1/tcp/30303/p2p/PeerA".to_owned()];
        let s = build_request_args_json(&req, &defaults).unwrap();
        let parsed: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(parsed["bootstrapPeers"], json!(defaults));
        assert_eq!(parsed["rate"], json!(100));
    }

    #[test]
    fn request_args_json_rejects_bad_auth_args_json() {
        let req = t::RequestRequest {
            identity_commitment: [1u8; 32],
            config: None,
            rate: None,
            auth_type: None,
            auth_payload: None,
            auth_provider: None,
            auth_args_json: Some(BoundedText::<0, 16384>::new("{not-json".to_owned()).unwrap()),
            discover: Some(false),
            allocator_peer_id: None,
            allocator_multiaddr: None,
            bootstrap_peers: None,
        };
        let err = build_request_args_json(&req, &[]).unwrap_err();
        assert_eq!(err.kind, t::FailureKind::InvalidRequest);
    }

    #[test]
    fn validate_bootstrap_peers_rejects_non_p2p_multiaddr() {
        let bad = vec![BoundedText::<1, 256>::new("/ip4/127.0.0.1/tcp/30303".to_owned()).unwrap()];
        assert!(validate_bootstrap_peers(&bad).is_err());
        let ok =
            vec![BoundedText::<1, 256>::new("/ip4/127.0.0.1/tcp/30303/p2p/16Uiu2A".to_owned()).unwrap()];
        assert_eq!(validate_bootstrap_peers(&ok).unwrap().len(), 1);
    }
}

#[cfg(test)]
mod panic_tests {
    /// What the planted panic says. It must not reach standard error.
    const TOKEN: &str = "planted-5c2e91";
    const PROBE: &str = "LCN_MODULE_PANIC_PROBE";

    /// The panic is on a thread the SDK does not know, as the library's own are. Each probe runs in
    /// a child process, without output capture, and its standard error is read.
    fn stderr_of(probe: &str) -> String {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "logos_module::panic_tests::a_panic_prints_no_message"])
            .args(["--nocapture", "--test-threads=1"])
            .env(PROBE, probe)
            .output()
            .unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        assert!(out.status.success(), "{stderr}");
        stderr
    }

    #[test]
    fn a_panic_prints_no_message() {
        match std::env::var(PROBE).as_deref() {
            Ok(probe) => {
                if probe == "init's call" {
                    super::quiet_panics();
                }
                assert!(std::thread::spawn(|| panic!("{TOKEN}")).join().is_err());
            }
            Err(_) => {
                let quiet = stderr_of("init's call");
                assert!(quiet.contains("(message not printed)"), "{quiet}");
                assert!(!quiet.contains(TOKEN), "{quiet}");
                // The control: without the call the message is printed, so the test would see it.
                assert!(stderr_of("no call").contains(TOKEN));
            }
        }
    }
}
