//! Bridges `paymaster_lp`'s `extern "C"` `lp_*` hooks to Logos Core `RouteSet` calls
//! so `authProvider` requests route dynamically to a configured auth-vector provider module.
//!
//! All `lp_*` symbols are kept internal to this cdylib via the canonical linker export list
//! (`membership_allocation_client_module.map` / `.exports`).

use ::logos_sdk as sdk;
use sdk::cbor::{self, DecodeOptions};
use sdk::consumer::{PreparedCall, Route, RouteSet};
use sdk::executor::{spawn_local, Poster};
use sdk::failure::{ErrorCode, Failure};
use sdk::runtime_control::logos::runtime::ModuleName;
use sdk::runtime_control::logos::runtime_control::{
    DescribeProviderRequest, DescribeProviderResponse, EstablishRouteRequest,
    EstablishRouteResponse, ListModulesRequest, ListModulesResponse,
    ProviderRequirementCardinality, RouteAccess, RouteState, State,
};
use sdk::typed::BoundedText;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::future::Future;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

const LP_OK: c_int = 0;
const LP_ERR: c_int = -1;

type LpResultCb = extern "C" fn(ok: c_int, json: *const c_char, user_data: *mut c_void);

static NEXT_REQ_KEY: AtomicU64 = AtomicU64::new(1);

struct AuthDispatcher {
    id: u64,
    route_set: Arc<RouteSet>,
    poster: Poster,
    routes: Mutex<HashMap<String, Route>>,
}

static DISPATCHER: Mutex<Option<Arc<AuthDispatcher>>> = Mutex::new(None);
static NEXT_DISPATCHER_ID: AtomicU64 = AtomicU64::new(1);

pub(crate) struct DispatcherGuard {
    id: u64,
}

impl Drop for DispatcherGuard {
    fn drop(&mut self) {
        let mut guard = DISPATCHER.lock().unwrap_or_else(|e| e.into_inner());
        if guard.as_ref().is_some_and(|d| d.id == self.id) {
            *guard = None;
        }
    }
}

pub(crate) fn install_dispatcher(route_set: Arc<RouteSet>, poster: Poster) -> DispatcherGuard {
    let id = NEXT_DISPATCHER_ID.fetch_add(1, Ordering::Relaxed);
    let dispatcher = Arc::new(AuthDispatcher {
        id,
        route_set,
        poster,
        routes: Mutex::new(HashMap::new()),
    });
    *DISPATCHER.lock().unwrap_or_else(|e| e.into_inner()) = Some(dispatcher);
    DispatcherGuard { id }
}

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

struct CallFuture<T> {
    _call: PreparedCall,
    slot: Arc<OneshotSlot<Result<T, Failure>>>,
}

impl<T> Future for CallFuture<T> {
    type Output = Result<T, Failure>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut g = self.slot.state.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(v) = g.value.take() {
            return Poll::Ready(v);
        }
        g.waker = Some(cx.waker().clone());
        Poll::Pending
    }
}

async fn rc_typed<Req, Resp>(
    route_set: &RouteSet,
    method: &str,
    req: &Req,
) -> Result<Resp, Failure>
where
    Req: sdk::typed::Typed,
    Resp: sdk::typed::Typed + Send + 'static,
{
    let slot = OneshotSlot::<Result<Resp, Failure>>::new();
    let slot_tx = Arc::clone(&slot);
    let call = route_set.prepare_rc_typed(method, req, None, move |res| {
        slot_tx.send(res);
    })?;
    call.submit();
    CallFuture { _call: call, slot }.await
}

fn schema_cbor_from_surface(surface: &[u8]) -> Result<Vec<u8>, Failure> {
    let val = cbor::decode(surface, &DecodeOptions::PAYLOAD)
        .map_err(|_| Failure::module("auth provider surface is not valid CBOR"))?;
    let primary = val
        .get("primary")
        .ok_or_else(|| Failure::module("auth provider surface has no primary contract"))?;
    let schema_text = primary
        .get("document")
        .or_else(|| primary.get("schema"))
        .and_then(cbor::Value::as_str)
        .ok_or_else(|| Failure::module("auth provider surface primary has no document text"))?;

    let mut out = Vec::with_capacity(schema_text.len() + 64);
    cbor::write_map_head(&mut out, 3);
    cbor::write_text(&mut out, "schema");
    cbor::write_text(&mut out, schema_text);
    cbor::write_text(&mut out, "interface_schemas");
    if let Some(ifaces) = val.get("interfaces").and_then(cbor::Value::as_array) {
        cbor::write_array_head(&mut out, ifaces.len());
        for iface in ifaces {
            if let (Some(doc), Some(commit)) = (
                iface.get("document").and_then(cbor::Value::as_str),
                iface.get("commitment"),
            ) {
                cbor::write_map_head(&mut out, 2);
                cbor::write_text(&mut out, "schema");
                cbor::write_text(&mut out, doc);
                cbor::write_text(&mut out, "commitment");
                write_cbor_value(&mut out, commit);
            } else {
                write_cbor_value(&mut out, iface);
            }
        }
    } else {
        cbor::write_array_head(&mut out, 0);
    }
    cbor::write_text(&mut out, "supporting_schemas");
    if let Some(supp) = primary
        .get("supporting_schemas")
        .and_then(cbor::Value::as_array)
    {
        cbor::write_array_head(&mut out, supp.len());
        for s in supp {
            if let (Some(doc), Some(commit)) = (
                s.get("document").and_then(cbor::Value::as_str),
                s.get("commitment"),
            ) {
                cbor::write_map_head(&mut out, 2);
                cbor::write_text(&mut out, "schema");
                cbor::write_text(&mut out, doc);
                cbor::write_text(&mut out, "commitment");
                write_cbor_value(&mut out, commit);
            } else {
                write_cbor_value(&mut out, s);
            }
        }
    } else {
        cbor::write_array_head(&mut out, 0);
    }
    Ok(out)
}

fn write_cbor_value(out: &mut Vec<u8>, v: &cbor::Value) {
    match v {
        cbor::Value::Uint(u) => cbor::write_uint(out, *u),
        cbor::Value::Nint(n) => cbor::write_head(out, 1, *n),
        cbor::Value::Bytes(b) => cbor::write_bytes(out, b),
        cbor::Value::Text { bytes, .. } => {
            cbor::write_head(out, 3, bytes.len() as u64);
            out.extend_from_slice(bytes);
        }
        cbor::Value::Bool(b) => cbor::write_bool(out, *b),
        cbor::Value::Array(xs) => {
            cbor::write_array_head(out, xs.len());
            for x in xs {
                write_cbor_value(out, x);
            }
        }
        cbor::Value::Map(entries) => {
            let mut sorted: Vec<(&cbor::Value, &cbor::Value, Vec<u8>)> = entries
                .iter()
                .map(|(k, v)| {
                    let mut kb = Vec::new();
                    write_cbor_value(&mut kb, k);
                    (k, v, kb)
                })
                .collect();
            sorted.sort_by(|a, b| a.2.len().cmp(&b.2.len()).then_with(|| a.2.cmp(&b.2)));
            cbor::write_map_head(out, sorted.len());
            for (_, v, kb) in sorted {
                out.extend_from_slice(&kb);
                write_cbor_value(out, v);
            }
        }
    }
}

pub(crate) fn json_to_cbor(v: &Value) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    write_json_as_cbor(&mut out, v)?;
    Ok(out)
}

fn write_json_as_cbor(out: &mut Vec<u8>, v: &Value) -> Result<(), String> {
    match v {
        Value::Null => return Err("null is unsupported in Logos deterministic CBOR".into()),
        Value::Bool(b) => cbor::write_bool(out, *b),
        Value::Number(n) => {
            if let Some(u) = n.as_u64() {
                cbor::write_uint(out, u);
            } else if let Some(i) = n.as_i64() {
                cbor::write_int(out, i);
            } else {
                return Err("floating-point numbers are unsupported in Logos CBOR".into());
            }
        }
        Value::String(s) => cbor::write_text(out, s),
        Value::Array(xs) => {
            let non_null: Vec<&Value> = xs.iter().filter(|x| !x.is_null()).collect();
            cbor::write_array_head(out, non_null.len());
            for x in non_null {
                write_json_as_cbor(out, x)?;
            }
        }
        Value::Object(map) => {
            let mut entries: Vec<(&str, &Value)> = map
                .iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k.as_str(), v))
                .collect();
            entries.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| a.0.cmp(b.0)));
            cbor::write_map_head(out, entries.len());
            for (k, val) in entries {
                cbor::write_text(out, k);
                write_json_as_cbor(out, val)?;
            }
        }
    }
    Ok(())
}

pub(crate) fn cbor_to_json(v: &cbor::Value) -> Value {
    match v {
        cbor::Value::Bool(b) => Value::Bool(*b),
        cbor::Value::Uint(u) => json!(*u),
        cbor::Value::Nint(n) => json!(-1i128 - (*n as i128)),
        cbor::Value::Text { bytes, .. } => {
            Value::String(String::from_utf8_lossy(bytes).into_owned())
        }
        cbor::Value::Bytes(b) => Value::String(hex::encode(b)),
        cbor::Value::Array(xs) => Value::Array(xs.iter().map(cbor_to_json).collect()),
        cbor::Value::Map(entries) => {
            let mut map = serde_json::Map::new();
            for (k, val) in entries {
                if let Some(ks) = k.as_str() {
                    map.insert(ks.to_owned(), cbor_to_json(val));
                }
            }
            Value::Object(map)
        }
    }
}

fn encode_auth_args(args_json: &str) -> Result<Vec<u8>, String> {
    let parsed: Value =
        serde_json::from_str(args_json).map_err(|e| format!("auth args JSON: {e}"))?;
    // `paymaster_client::auth_payload` calls `call_module_json(provider, "produce_auth_vector", &[prod_json])`.
    let cbor_obj = match parsed {
        Value::Array(mut arr) if arr.len() == 1 => match arr.remove(0) {
            Value::String(inner) => match serde_json::from_str::<Value>(&inner) {
                Ok(Value::Object(map)) => Value::Object(map),
                _ => json!({ "request_json": inner }),
            },
            other @ Value::Object(_) => other,
            other => json!({ "request": other }),
        },
        other @ Value::Object(_) => other,
        other => json!({ "args": other }),
    };
    json_to_cbor(&cbor_obj)
}

async fn invoke_over_route(
    dispatcher: Arc<AuthDispatcher>,
    target: String,
    method: String,
    args_json: String,
    timeout_ms: Option<u64>,
) -> Result<String, (String, String)> {
    let route = ensure_route(&dispatcher, &target)
        .await
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    let params = encode_auth_args(&args_json)
        .map_err(|e| ("invalid_args".to_owned(), e))?;
    let slot = OneshotSlot::<Result<Vec<u8>, Failure>>::new();
    let slot_tx = Arc::clone(&slot);
    let call = route
        .prepare_raw(&method, &params, timeout_ms, false, move |res| {
            slot_tx.send(res);
        })
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    call.submit();
    let reply_bytes = CallFuture { _call: call, slot }
        .await
        .map_err(|f| (code_str(f.code()), failure_msg(&f)))?;
    let val = cbor::decode(&reply_bytes, &DecodeOptions::PAYLOAD)
        .map_err(|_| ("call_failed".to_owned(), "auth provider returned invalid CBOR".to_owned()))?;
    let json_val = cbor_to_json(&val);
    Ok(json_val.to_string())
}

async fn ensure_route(dispatcher: &Arc<AuthDispatcher>, target: &str) -> Result<Route, Failure> {
    if let Some(existing) = dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(target)
        .cloned()
    {
        return Ok(existing);
    }
    let module_name = ModuleName(
        BoundedText::<1, 64>::new(target.to_owned()).map_err(|_| {
            Failure::new(
                ErrorCode::InvalidParams,
                format!("invalid auth provider module name: {target}"),
            )
        })?,
    );
    let list_req = ListModulesRequest {
        cursor: None,
        instance: None,
        limit: Some(16),
        module: Some(module_name),
    };
    let listed: ListModulesResponse =
        rc_typed(&dispatcher.route_set, "list_modules", &list_req).await?;
    let rec = listed
        .modules
        .into_iter()
        .find(|m| m.state == State::Ready && m.provider.is_some() && m.primary_contract.is_some())
        .ok_or_else(|| {
            Failure::new(
                ErrorCode::NotReady,
                format!("no ready auth provider module named '{target}'"),
            )
        })?;
    let provider_addr = rec.provider.expect("checked");
    let contract = rec.primary_contract.expect("checked");

    let desc_req = DescribeProviderRequest {
        provider: provider_addr.clone(),
    };
    let desc: DescribeProviderResponse =
        rc_typed(&dispatcher.route_set, "describe_provider", &desc_req).await?;
    let schema_cbor = schema_cbor_from_surface(desc.surface.as_bytes())?;

    let key = NEXT_REQ_KEY.fetch_add(1, Ordering::Relaxed);
    let est_req = EstablishRouteRequest {
        request_key: BoundedText::<1, 128>::new(format!("mac-auth-{key}")).expect("short key"),
        contract: contract.clone(),
        cardinality: ProviderRequirementCardinality::Single,
        provider: Some(provider_addr),
        access: RouteAccess {
            methods: None,
            publish_events: None,
            subscribe_events: None,
        },
    };
    let est: EstablishRouteResponse =
        rc_typed(&dispatcher.route_set, "establish_route", &est_req).await?;
    let route_rec = est
        .routes
        .into_iter()
        .find(|r| r.state == RouteState::Ready)
        .ok_or_else(|| {
            Failure::module(format!("no ready route established for auth provider '{target}'"))
        })?;

    let target_key = target.to_owned();
    let weak_disp = Arc::downgrade(dispatcher);
    let route = dispatcher.route_set.materialize(
        route_rec.route.0.as_str(),
        contract.schema_root,
        &schema_cbor,
        Some(Box::new(move |_| {
            if let Some(d) = weak_disp.upgrade() {
                if let Some(old) = d
                    .routes
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .remove(&target_key)
                {
                    old.release();
                }
            }
        })),
    )?;
    dispatcher
        .routes
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(target.to_owned(), route.clone());
    Ok(route)
}

fn code_str(code: ErrorCode) -> String {
    match code {
        ErrorCode::InvalidParams => "invalid_args".to_owned(),
        ErrorCode::NotAuthorised => "unauthorized".to_owned(),
        ErrorCode::MethodNotFound | ErrorCode::NotReady => "object_unavailable".to_owned(),
        ErrorCode::Timeout => "timeout".to_owned(),
        _ => "call_failed".to_owned(),
    }
}

fn failure_msg(f: &Failure) -> String {
    match f.message() {
        Some(m) if !m.is_empty() => m.to_owned(),
        _ => format!("{:?}", f.code()),
    }
}

fn error_json(code: &str, message: &str) -> String {
    json!({
        "code": code,
        "message": message,
        "origin": "membership_allocation_client_module",
    })
    .to_string()
}

fn alloc_c_string(s: &str) -> *mut c_char {
    let clean = s.replace('\0', " ");
    CString::new(clean)
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

struct LpClientBox {
    target: String,
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_client_create(
    target_module: *const c_char,
    _origin_module: *const c_char,
    _target_transport_json: *const c_char,
    _capability_transport_json: *const c_char,
) -> *mut c_void {
    if target_module.is_null() {
        return std::ptr::null_mut();
    }
    let target = unsafe { CStr::from_ptr(target_module) }
        .to_string_lossy()
        .into_owned();
    if target.is_empty() {
        return std::ptr::null_mut();
    }
    Box::into_raw(Box::new(LpClientBox { target })).cast::<c_void>()
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_invoke(
    client: *mut c_void,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    out_result_json: *mut *mut c_char,
    out_error_json: *mut *mut c_char,
) -> c_int {
    if !out_result_json.is_null() {
        unsafe { *out_result_json = std::ptr::null_mut() };
    }
    if !out_error_json.is_null() {
        unsafe { *out_error_json = std::ptr::null_mut() };
    }
    let write_err = |code: &str, msg: &str| {
        if !out_error_json.is_null() {
            unsafe { *out_error_json = alloc_c_string(&error_json(code, msg)) };
        }
        LP_ERR
    };
    if client.is_null() || method.is_null() {
        return write_err("invalid_args", "lp_invoke: null client or method");
    }
    let target = unsafe { &*(client as *const LpClientBox) }.target.clone();
    let method_str = unsafe { CStr::from_ptr(method) }
        .to_string_lossy()
        .into_owned();
    let args_str = if args_json.is_null() {
        "[]".to_owned()
    } else {
        unsafe { CStr::from_ptr(args_json) }
            .to_string_lossy()
            .into_owned()
    };
    let dispatcher = DISPATCHER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(dispatcher) = dispatcher else {
        return write_err(
            "object_unavailable",
            &format!("no route runtime available for auth provider '{target}'"),
        );
    };
    let timeout_opt = u64::try_from(timeout_ms).ok().filter(|&ms| ms > 0);
    let (tx, rx) = mpsc::channel::<Result<String, (String, String)>>();
    let poster = dispatcher.poster.clone();
    let posted = poster.post(move || {
        spawn_local(async move {
            let res = invoke_over_route(dispatcher, target, method_str, args_str, timeout_opt).await;
            let _ = tx.send(res);
        });
    });
    if !posted {
        return write_err("object_unavailable", "module is shutting down");
    }
    let wait = Duration::from_millis(timeout_opt.unwrap_or(30_000) + 5_000);
    match rx.recv_timeout(wait) {
        Ok(Ok(json_res)) => {
            if !out_result_json.is_null() {
                unsafe { *out_result_json = alloc_c_string(&json_res) };
            }
            LP_OK
        }
        Ok(Err((code, msg))) => write_err(&code, &msg),
        Err(_) => write_err("timeout", "auth provider call timed out"),
    }
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_invoke_async(
    client: *mut c_void,
    method: *const c_char,
    args_json: *const c_char,
    timeout_ms: c_int,
    cb: Option<LpResultCb>,
    user_data: *mut c_void,
) -> c_int {
    let Some(cb) = cb else {
        return LP_ERR;
    };
    if client.is_null() || method.is_null() {
        return LP_ERR;
    }
    let target = unsafe { &*(client as *const LpClientBox) }.target.clone();
    let method_str = unsafe { CStr::from_ptr(method) }
        .to_string_lossy()
        .into_owned();
    let args_str = if args_json.is_null() {
        "[]".to_owned()
    } else {
        unsafe { CStr::from_ptr(args_json) }
            .to_string_lossy()
            .into_owned()
    };
    let dispatcher = DISPATCHER
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let Some(dispatcher) = dispatcher else {
        let err = CString::new(error_json(
            "object_unavailable",
            &format!("no route runtime available for auth provider '{target}'"),
        ))
        .unwrap_or_else(|_| CString::new("{\"code\":\"object_unavailable\"}").unwrap());
        cb(0, err.as_ptr(), user_data);
        return LP_OK;
    };
    let timeout_opt = u64::try_from(timeout_ms).ok().filter(|&ms| ms > 0);
    let ud = user_data as usize;
    let poster = dispatcher.poster.clone();
    let posted = poster.post(move || {
        spawn_local(async move {
            let res = invoke_over_route(dispatcher, target, method_str, args_str, timeout_opt).await;
            let raw_ud = ud as *mut c_void;
            match res {
                Ok(json_res) => {
                    let clean = json_res.replace('\0', " ");
                    let c = CString::new(clean).unwrap_or_default();
                    cb(1, c.as_ptr(), raw_ud);
                }
                Err((code, msg)) => {
                    let clean = error_json(&code, &msg).replace('\0', " ");
                    let c = CString::new(clean).unwrap_or_default();
                    cb(0, c.as_ptr(), raw_ud);
                }
            }
        });
    });
    if !posted {
        return LP_ERR;
    }
    LP_OK
}

#[cfg(not(test))]
#[no_mangle]
pub unsafe extern "C" fn lp_string_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_cbor_roundtrip() {
        let orig = json!({
            "auth_type": "peer-any",
            "count": 42,
            "ok": true,
            "items": ["a", "b"],
        });
        let bytes = json_to_cbor(&orig).unwrap();
        let decoded = cbor::decode(&bytes, &DecodeOptions::PAYLOAD).unwrap();
        assert_eq!(cbor_to_json(&decoded), orig);
    }

    #[test]
    fn encode_auth_args_unwraps_single_json_string() {
        let inner = json!({"auth_type": "t", "domain": "d"}).to_string();
        let bytes = encode_auth_args(&json!([inner]).to_string()).unwrap();
        let decoded = cbor::decode(&bytes, &DecodeOptions::PAYLOAD).unwrap();
        assert_eq!(cbor_to_json(&decoded), json!({"auth_type": "t", "domain": "d"}));
    }
}
