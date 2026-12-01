//! Pure-Rust embedded libp2p allocation node shim (replacing `src/own_node.cpp` with zero
//! `libstdc++` dependency). Calls `nim-libp2p`'s `cbind` static library through `own_node_c.c`
//! and implements the exact `allocation_node_call` / `allocation_node_free` interface used by
//! `rust-lib/src/node.rs`.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::{c_char, c_int, c_void, CStr, CString};
use std::sync::{mpsc, Mutex, OnceLock, RwLock};
use std::time::Duration;

use serde_json::{json, Value};

use crate::lp::{b64, b64_decode};

const CREATE_WAIT_MS: u64 = 10_000;
const START_WAIT_MS: u64 = 15_000;
const CALL_WAIT_MS: u64 = 10_000;
const WAIT_SLACK_MS: u64 = 5_000;
const DEFAULT_REQUEST_MS: i64 = 10_000;
const READ_MAX_BYTES: i64 = 1 << 20;
const LOOKUP_BUCKETS: i64 = 16;
const LOOKUP_PEERS_PER_BUCKET: i64 = 5;
const KAD_REPLICATION: i64 = 20;
const SLOTS_TAKEN: &str = "connections limit reached";

#[repr(C)]
struct MacBootstrapPeer {
    peer_id: *const c_char,
    addrs: *const *const c_char,
    addrs_len: usize,
}

extern "C" {
    fn mac_libp2p_create(
        peers: *const MacBootstrapPeer,
        peers_len: usize,
        priv_key: *const u8,
        priv_key_len: usize,
        max_connections: i64,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_start(ctx: *mut c_void, ud: *mut c_void) -> c_int;
    fn mac_libp2p_destroy(ctx: *mut c_void) -> c_int;
    fn mac_libp2p_peer_info(ctx: *mut c_void, ud: *mut c_void) -> c_int;
    fn mac_libp2p_valid_direction(direction: i64) -> c_int;
    fn mac_libp2p_connected_peers(ctx: *mut c_void, direction: i64, ud: *mut c_void) -> c_int;
    fn mac_libp2p_connected_peers_any(ctx: *mut c_void, ud: *mut c_void) -> c_int;
    fn mac_libp2p_disconnect(ctx: *mut c_void, peer_id: *const c_char, ud: *mut c_void) -> c_int;
    fn mac_libp2p_register_interest(
        ctx: *mut c_void,
        service_id: *const c_char,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_lookup(
        ctx: *mut c_void,
        service_id: *const c_char,
        service_data: *const u8,
        service_data_len: usize,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_dial(
        ctx: *mut c_void,
        peer_id: *const c_char,
        proto: *const c_char,
        addrs: *const *const c_char,
        addrs_len: usize,
        force_dial: bool,
        timeout_ms: i64,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_stream_write_lp(
        ctx: *mut c_void,
        stream_id: u64,
        data: *const u8,
        data_len: usize,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_stream_read_lp(
        ctx: *mut c_void,
        stream_id: u64,
        max_size: i64,
        ud: *mut c_void,
    ) -> c_int;
    fn mac_libp2p_stream_close(ctx: *mut c_void, stream_id: u64, ud: *mut c_void) -> c_int;
    fn mac_libp2p_stream_release(ctx: *mut c_void, stream_id: u64, ud: *mut c_void) -> c_int;
    fn mac_libp2p_new_private_key(ud: *mut c_void) -> c_int;
}

struct Reply {
    ok: bool,
    error: String,
    value: Value,
    created: usize,
}

impl Reply {
    fn success(value: Value) -> Self {
        Self {
            ok: true,
            error: String::new(),
            value,
            created: 0,
        }
    }

    fn failure(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            error: error.into(),
            value: Value::Null,
            created: 0,
        }
    }
}

unsafe fn c_msg(msg: *const c_char) -> String {
    if msg.is_null() {
        String::new()
    } else {
        unsafe { CStr::from_ptr(msg) }.to_string_lossy().into_owned()
    }
}

unsafe fn slice_utf8(data: *const c_char, len: usize) -> String {
    if data.is_null() || len == 0 {
        return String::new();
    }
    let bytes = unsafe { std::slice::from_raw_parts(data.cast::<u8>(), len) };
    String::from_utf8_lossy(bytes).into_owned()
}

struct Pending {
    tx: mpsc::Sender<Reply>,
    walk_generation: Option<u64>,
    acc_ok: bool,
    acc_err: String,
    acc_peers: Vec<Value>,
    acc_peer_id: String,
    acc_addrs: Vec<Value>,
    acc_records: Vec<RecordBuf>,
}

struct RecordBuf {
    peer_id: String,
    seq_no: u64,
    addrs: Vec<Value>,
    services: Vec<Value>,
}

impl Pending {
    fn new(tx: mpsc::Sender<Reply>, walk_generation: Option<u64>) -> *mut c_void {
        Box::into_raw(Box::new(Self {
            tx,
            walk_generation,
            acc_ok: false,
            acc_err: String::new(),
            acc_peers: Vec::new(),
            acc_peer_id: String::new(),
            acc_addrs: Vec::new(),
            acc_records: Vec::new(),
        }))
        .cast::<c_void>()
    }

    unsafe fn settle(ud: *mut c_void, reply: Reply) {
        if ud.is_null() {
            return;
        }
        let pending = unsafe { Box::from_raw(ud.cast::<Self>()) };
        if let Some(gen) = pending.walk_generation {
            own_node().walk_ended(gen);
        }
        let _ = pending.tx.send(reply);
    }
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_done(ud: *mut c_void, code: c_int, msg: *const c_char) {
    let reply = if code == 0 {
        Reply::success(Value::Null)
    } else {
        Reply::failure(unsafe { c_msg(msg) })
    };
    unsafe { Pending::settle(ud, reply) };
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_key(
    ud: *mut c_void,
    code: c_int,
    data: *const u8,
    len: usize,
    msg: *const c_char,
) {
    let reply = if code == 0 {
        let key_hex = if data.is_null() || len == 0 {
            String::new()
        } else {
            hex::encode(unsafe { std::slice::from_raw_parts(data, len) })
        };
        Reply::success(Value::String(key_hex))
    } else {
        Reply::failure(unsafe { c_msg(msg) })
    };
    unsafe { Pending::settle(ud, reply) };
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_created(
    ud: *mut c_void,
    code: c_int,
    ctx: *mut c_void,
    msg: *const c_char,
) {
    let reply = if code == 0 {
        Reply {
            ok: true,
            error: String::new(),
            value: Value::Null,
            created: ctx as usize,
        }
    } else {
        Reply::failure(unsafe { c_msg(msg) })
    };
    unsafe { Pending::settle(ud, reply) };
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peers_begin(ud: *mut c_void, code: c_int, msg: *const c_char) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_ok = code == 0;
    if !p.acc_ok {
        p.acc_err = unsafe { c_msg(msg) };
    }
    p.acc_peers.clear();
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peers_push(ud: *mut c_void, data: *const c_char, len: usize) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_peers.push(Value::String(unsafe { slice_utf8(data, len) }));
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peers_finish(ud: *mut c_void) {
    if ud.is_null() {
        return;
    }
    let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
    let reply = if pending.acc_ok {
        Reply::success(Value::Array(pending.acc_peers))
    } else {
        Reply::failure(pending.acc_err)
    };
    let _ = pending.tx.send(reply);
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peer_info_begin(
    ud: *mut c_void,
    code: c_int,
    peer_id: *const c_char,
    peer_id_len: usize,
    msg: *const c_char,
) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_ok = code == 0;
    if p.acc_ok {
        p.acc_peer_id = unsafe { slice_utf8(peer_id, peer_id_len) };
    } else {
        p.acc_err = unsafe { c_msg(msg) };
    }
    p.acc_addrs.clear();
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peer_info_addr(
    ud: *mut c_void,
    data: *const c_char,
    len: usize,
) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_addrs.push(Value::String(unsafe { slice_utf8(data, len) }));
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_peer_info_finish(ud: *mut c_void) {
    if ud.is_null() {
        return;
    }
    let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
    let reply = if pending.acc_ok {
        Reply::success(json!({
            "peerId": pending.acc_peer_id,
            "addrs": pending.acc_addrs,
        }))
    } else {
        Reply::failure(pending.acc_err)
    };
    let _ = pending.tx.send(reply);
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_dialed(
    ud: *mut c_void,
    code: c_int,
    stream_id: u64,
    msg: *const c_char,
) {
    let reply = if code == 0 {
        Reply::success(json!(stream_id))
    } else {
        Reply::failure(unsafe { c_msg(msg) })
    };
    unsafe { Pending::settle(ud, reply) };
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_read(
    ud: *mut c_void,
    code: c_int,
    data: *const u8,
    len: usize,
    msg: *const c_char,
) {
    let reply = if code == 0 {
        let encoded = if data.is_null() || len == 0 {
            String::new()
        } else {
            b64(unsafe { std::slice::from_raw_parts(data, len) })
        };
        Reply::success(Value::String(encoded))
    } else {
        Reply::failure(unsafe { c_msg(msg) })
    };
    unsafe { Pending::settle(ud, reply) };
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_records_begin(ud: *mut c_void, code: c_int, msg: *const c_char) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_ok = code == 0;
    if !p.acc_ok {
        p.acc_err = unsafe { c_msg(msg) };
    }
    p.acc_records.clear();
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_records_peer(
    ud: *mut c_void,
    peer_id: *const c_char,
    peer_id_len: usize,
    seq_no: u64,
) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    p.acc_records.push(RecordBuf {
        peer_id: unsafe { slice_utf8(peer_id, peer_id_len) },
        seq_no,
        addrs: Vec::new(),
        services: Vec::new(),
    });
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_records_addr(
    ud: *mut c_void,
    addr: *const c_char,
    addr_len: usize,
) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    if let Some(last) = p.acc_records.last_mut() {
        last.addrs.push(Value::String(unsafe { slice_utf8(addr, addr_len) }));
    }
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_records_service(
    ud: *mut c_void,
    id: *const c_char,
    id_len: usize,
    data: *const u8,
    data_len: usize,
) {
    if ud.is_null() {
        return;
    }
    let p = unsafe { &mut *ud.cast::<Pending>() };
    if let Some(last) = p.acc_records.last_mut() {
        let encoded = if data.is_null() || data_len == 0 {
            String::new()
        } else {
            b64(unsafe { std::slice::from_raw_parts(data, data_len) })
        };
        last.services.push(json!({
            "id": unsafe { slice_utf8(id, id_len) },
            "data": encoded,
        }));
    }
}

#[no_mangle]
pub unsafe extern "C" fn mac_rs_on_records_finish(ud: *mut c_void) {
    if ud.is_null() {
        return;
    }
    let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
    if let Some(gen) = pending.walk_generation {
        own_node().walk_ended(gen);
    }
    let reply = if pending.acc_ok {
        let recs: Vec<Value> = pending
            .acc_records
            .into_iter()
            .map(|r| {
                json!({
                    "peerId": r.peer_id,
                    "seqNo": r.seq_no,
                    "addrs": r.addrs,
                    "services": r.services,
                })
            })
            .collect();
        Reply::success(Value::Array(recs))
    } else {
        Reply::failure(pending.acc_err)
    };
    let _ = pending.tx.send(reply);
}

fn await_call<F>(what: &str, wait_ms: u64, walk_generation: Option<u64>, submit: F) -> Reply
where
    F: FnOnce(*mut c_void) -> c_int,
{
    let (tx, rx) = mpsc::channel::<Reply>();
    let ud = Pending::new(tx, walk_generation);
    let rc = submit(ud);
    if rc != 0 {
        if rx.try_recv().is_err() {
            let pending = unsafe { Box::from_raw(ud.cast::<Pending>()) };
            if let Some(gen) = pending.walk_generation {
                own_node().walk_ended(gen);
            }
        }
        return Reply::failure(format!("{what} (ret={rc})"));
    }
    match rx.recv_timeout(Duration::from_millis(wait_ms)) {
        Ok(mut reply) => {
            if !reply.ok {
                reply.error = format!("{what}: {}", reply.error);
            }
            reply
        }
        Err(_) => Reply::failure(format!("{what}: timeout")),
    }
}

struct WalkState {
    generation: u64,
    walks: usize,
}

struct KeepState {
    bootstrap: BTreeSet<String>,
    asking: BTreeMap<String, usize>,
}

struct OwnNode {
    creating: Mutex<()>,
    ctx: RwLock<usize>,
    walk: Mutex<WalkState>,
    keep: Mutex<KeepState>,
    releasing: Mutex<()>,
}

impl OwnNode {
    fn new() -> Self {
        Self {
            creating: Mutex::new(()),
            ctx: RwLock::new(0),
            walk: Mutex::new(WalkState {
                generation: 0,
                walks: 0,
            }),
            keep: Mutex::new(KeepState {
                bootstrap: BTreeSet::new(),
                asking: BTreeMap::new(),
            }),
            releasing: Mutex::new(()),
        }
    }

    fn context(&self) -> usize {
        *self.ctx.read().unwrap_or_else(|e| e.into_inner())
    }

    fn new_generation(&self) {
        let mut w = self.walk.lock().unwrap_or_else(|e| e.into_inner());
        w.generation = w.generation.wrapping_add(1);
        w.walks = 0;
    }

    fn walk_started(&self) -> u64 {
        let mut w = self.walk.lock().unwrap_or_else(|e| e.into_inner());
        w.walks += 1;
        w.generation
    }

    fn walk_ended(&self, generation: u64) {
        let mut w = self.walk.lock().unwrap_or_else(|e| e.into_inner());
        if w.generation == generation && w.walks > 0 {
            w.walks -= 1;
        }
    }

    fn walking(&self) -> bool {
        self.walk.lock().unwrap_or_else(|e| e.into_inner()).walks > 0
    }

    fn kept(&self, peer: &str) -> bool {
        let k = self.keep.lock().unwrap_or_else(|e| e.into_inner());
        k.bootstrap.contains(peer) || k.asking.get(peer).copied().unwrap_or(0) > 0
    }

    fn with_context<F>(&self, what: &str, wait_ms: u64, walk_generation: Option<u64>, submit: F) -> Reply
    where
        F: FnOnce(*mut c_void, *mut c_void) -> c_int,
    {
        await_call(what, wait_ms, walk_generation, |ud| {
            let guard = self.ctx.read().unwrap_or_else(|e| e.into_inner());
            let ptr = *guard as *mut c_void;
            if ptr.is_null() {
                unsafe { Pending::settle(ud, Reply::failure("No libp2p context")) };
                return 0;
            }
            submit(ptr, ud)
        })
    }

    fn create(&self, config: &Value) -> Reply {
        let _creating = self.creating.lock().unwrap_or_else(|e| e.into_inner());
        if self.context() != 0 {
            return Reply::failure("node already created");
        }
        let mut peer_ids_c: Vec<CString> = Vec::new();
        let mut peer_id_strings: Vec<String> = Vec::new();
        let mut peer_addrs_c: Vec<Vec<CString>> = Vec::new();
        if let Some(arr) = config.get("bootstrapNodes") {
            let Some(list) = arr.as_array() else {
                return Reply::failure("bootstrapNodes must be an array");
            };
            for peer in list {
                let Some(pid) = peer.get("peerId").and_then(Value::as_str) else {
                    return Reply::failure("bootstrapNodes entries need a peerId string");
                };
                let Ok(pid_c) = CString::new(pid) else {
                    return Reply::failure("bootstrapNodes peerId contains NUL");
                };
                let mut addrs_c = Vec::new();
                if let Some(addrs) = peer.get("addrs") {
                    let Some(alist) = addrs.as_array() else {
                        return Reply::failure("bootstrapNodes addrs must be strings");
                    };
                    for a in alist {
                        let Some(s) = a.as_str() else {
                            return Reply::failure("bootstrapNodes addrs must be strings");
                        };
                        let Ok(ac) = CString::new(s) else {
                            return Reply::failure("bootstrapNodes addr contains NUL");
                        };
                        addrs_c.push(ac);
                    }
                }
                peer_id_strings.push(pid.to_owned());
                peer_ids_c.push(pid_c);
                peer_addrs_c.push(addrs_c);
            }
        }
        let mut key_bytes: Vec<u8> = Vec::new();
        if let Some(key_hex) = config.get("privKey").and_then(Value::as_str) {
            match hex::decode(key_hex) {
                Ok(b) => key_bytes = b,
                Err(_) => return Reply::failure("privKey is not hex"),
            }
        }
        let addr_ptrs: Vec<Vec<*const c_char>> = peer_addrs_c
            .iter()
            .map(|v| v.iter().map(|c| c.as_ptr()).collect())
            .collect();
        let peers_ffi: Vec<MacBootstrapPeer> = peer_ids_c
            .iter()
            .zip(addr_ptrs.iter())
            .map(|(pid, addrs)| MacBootstrapPeer {
                peer_id: pid.as_ptr(),
                addrs: if addrs.is_empty() {
                    std::ptr::null()
                } else {
                    addrs.as_ptr()
                },
                addrs_len: addrs.len(),
            })
            .collect();

        let max_connections =
            LOOKUP_BUCKETS * LOOKUP_PEERS_PER_BUCKET + KAD_REPLICATION + peers_ffi.len() as i64 + 1;
        let reply = await_call("libp2p_ctx_create failed", CREATE_WAIT_MS, None, |ud| unsafe {
            mac_libp2p_create(
                if peers_ffi.is_empty() {
                    std::ptr::null()
                } else {
                    peers_ffi.as_ptr()
                },
                peers_ffi.len(),
                if key_bytes.is_empty() {
                    std::ptr::null()
                } else {
                    key_bytes.as_ptr()
                },
                key_bytes.len(),
                max_connections,
                ud,
            )
        });
        if !reply.ok {
            return reply;
        }
        if reply.created == 0 {
            return Reply::failure("libp2p_ctx_create failed: no context returned");
        }
        *self.ctx.write().unwrap_or_else(|e| e.into_inner()) = reply.created;
        self.new_generation();
        self.keep.lock().unwrap_or_else(|e| e.into_inner()).bootstrap =
            peer_id_strings.into_iter().collect();
        Reply::success(Value::Null)
    }

    fn start(&self) -> Reply {
        self.with_context("Failed to start libp2p", START_WAIT_MS, None, |ctx, ud| unsafe {
            mac_libp2p_start(ctx, ud)
        })
    }

    fn destroy(&self) -> Reply {
        let _creating = self.creating.lock().unwrap_or_else(|e| e.into_inner());
        let doomed = {
            let mut g = self.ctx.write().unwrap_or_else(|e| e.into_inner());
            let old = *g;
            *g = 0;
            old
        };
        self.new_generation();
        if doomed == 0 {
            return Reply::success(Value::Null);
        }
        let rc = unsafe { mac_libp2p_destroy(doomed as *mut c_void) };
        if rc != 0 {
            return Reply::failure(format!("libp2p_ctx_destroy failed (rc={rc})"));
        }
        Reply::success(Value::Null)
    }

    fn peer_info(&self) -> Reply {
        self.with_context("Failed to get peer info", CALL_WAIT_MS, None, |ctx, ud| unsafe {
            mac_libp2p_peer_info(ctx, ud)
        })
    }

    fn connected_peers(&self, direction: i64) -> Reply {
        if unsafe { mac_libp2p_valid_direction(direction) } == 0 {
            return Reply::failure(format!(
                "Failed to get connected peers: invalid direction: {direction}"
            ));
        }
        self.with_context(
            "Failed to get connected peers",
            CALL_WAIT_MS,
            None,
            |ctx, ud| unsafe { mac_libp2p_connected_peers(ctx, direction, ud) },
        )
    }

    fn register_interest(&self, service_id: &str) -> Reply {
        let Ok(sid_c) = CString::new(service_id) else {
            return Reply::failure("Failed to register interest: serviceId contains NUL");
        };
        self.with_context(
            "Failed to register interest",
            CALL_WAIT_MS,
            None,
            |ctx, ud| unsafe { mac_libp2p_register_interest(ctx, sid_c.as_ptr(), ud) },
        )
    }

    fn lookup(&self, service_id: &str, service_data: &str, wait_ms: i64) -> Reply {
        let Ok(sid_c) = CString::new(service_id) else {
            return Reply::failure("Failed to lookup: serviceId contains NUL");
        };
        let data = service_data.as_bytes();
        let wait = if wait_ms > 0 {
            wait_ms as u64
        } else {
            CALL_WAIT_MS
        };
        let gen = self.walk_started();
        let mut reply = self.with_context("Failed to lookup", wait, Some(gen), |ctx, ud| unsafe {
            mac_libp2p_lookup(
                ctx,
                sid_c.as_ptr(),
                if data.is_empty() {
                    std::ptr::null()
                } else {
                    data.as_ptr()
                },
                data.len(),
                ud,
            )
        });
        if reply.ok && reply.value.is_null() {
            reply.value = Value::Array(Vec::new());
        }
        let mut advertisers = BTreeSet::new();
        if reply.ok {
            if let Some(arr) = reply.value.as_array() {
                for rec in arr {
                    if let Some(pid) = rec.get("peerId").and_then(Value::as_str) {
                        advertisers.insert(pid.to_owned());
                    }
                }
            }
        }
        self.close_idle(&advertisers);
        reply
    }

    fn close_idle(&self, advertisers: &BTreeSet<String>) -> usize {
        let _releasing = self.releasing.lock().unwrap_or_else(|e| e.into_inner());
        if self.walking() {
            return 0;
        }
        let peers = self.with_context(
            "Failed to get connected peers",
            CALL_WAIT_MS,
            None,
            |ctx, ud| unsafe { mac_libp2p_connected_peers_any(ctx, ud) },
        );
        let Some(list) = peers.ok.then(|| peers.value.as_array()).flatten() else {
            return 0;
        };
        let mut closed = 0usize;
        for seen in list {
            let Some(peer) = seen.as_str() else {
                continue;
            };
            if advertisers.contains(peer) || self.kept(peer) {
                continue;
            }
            if self.walking() {
                break;
            }
            let Ok(peer_c) = CString::new(peer) else {
                continue;
            };
            let gone = self.with_context("Failed to disconnect", CALL_WAIT_MS, None, |ctx, ud| unsafe {
                mac_libp2p_disconnect(ctx, peer_c.as_ptr(), ud)
            });
            if gone.ok {
                closed += 1;
            }
        }
        if closed > 0 {
            eprintln!(
                "membership_allocation_client: closed {closed} of {} connections lookups left open",
                list.len()
            );
        }
        closed
    }

    fn release_stream(&self, stream_id: u64) {
        let _ = self.with_context("Failed to close stream", CALL_WAIT_MS, None, |ctx, ud| unsafe {
            mac_libp2p_stream_close(ctx, stream_id, ud)
        });
        let _ = self.with_context("Failed to release stream", CALL_WAIT_MS, None, |ctx, ud| unsafe {
            mac_libp2p_stream_release(ctx, stream_id, ud)
        });
    }

    fn request(&self, args: &Value) -> Reply {
        if !args.is_object() {
            return Reply::failure("protocolRequest: invalid JSON object arg");
        }
        let Some(peer_id) = args.get("peerId").and_then(Value::as_str) else {
            return Reply::failure(
                "protocolRequest: bad args (need {peerId,proto,multiaddrs?,requestB64,timeoutMs?})",
            );
        };
        let Some(proto) = args.get("proto").and_then(Value::as_str) else {
            return Reply::failure(
                "protocolRequest: bad args (need {peerId,proto,multiaddrs?,requestB64,timeoutMs?})",
            );
        };
        let Some(req_b64) = args.get("requestB64").and_then(Value::as_str) else {
            return Reply::failure(
                "protocolRequest: bad args (need {peerId,proto,multiaddrs?,requestB64,timeoutMs?})",
            );
        };
        let Ok(body) = b64_decode(req_b64) else {
            return Reply::failure("protocolRequest: bad requestB64");
        };
        let mut multiaddrs_c: Vec<CString> = Vec::new();
        if let Some(arr) = args.get("multiaddrs") {
            if let Some(list) = arr.as_array() {
                for a in list {
                    let Some(s) = a.as_str() else {
                        return Reply::failure(
                            "protocolRequest: bad args (need {peerId,proto,multiaddrs?,requestB64,timeoutMs?})",
                        );
                    };
                    let Ok(ac) = CString::new(s) else {
                        return Reply::failure("protocolRequest: multiaddr contains NUL");
                    };
                    multiaddrs_c.push(ac);
                }
            }
        }
        let mut timeout_ms = args
            .get("timeoutMs")
            .and_then(Value::as_i64)
            .unwrap_or(0);
        if timeout_ms <= 0 {
            timeout_ms = DEFAULT_REQUEST_MS;
        }
        let (Ok(peer_c), Ok(proto_c)) = (CString::new(peer_id), CString::new(proto)) else {
            return Reply::failure("protocolRequest: peerId/proto contains NUL");
        };
        let addr_ptrs: Vec<*const c_char> = multiaddrs_c.iter().map(|c| c.as_ptr()).collect();

        let _asking = AskingGuard::new(self, peer_id.to_owned());
        let wait_ms = (timeout_ms as u64).saturating_add(WAIT_SLACK_MS);
        let do_dial = |force: bool| {
            self.with_context("Failed to dial", wait_ms, None, |ctx, ud| unsafe {
                mac_libp2p_dial(
                    ctx,
                    peer_c.as_ptr(),
                    proto_c.as_ptr(),
                    if addr_ptrs.is_empty() {
                        std::ptr::null()
                    } else {
                        addr_ptrs.as_ptr()
                    },
                    addr_ptrs.len(),
                    force,
                    timeout_ms,
                    ud,
                )
            })
        };

        let mut dialed = do_dial(false);
        let slots_taken = |r: &Reply| !r.ok && r.error.contains(SLOTS_TAKEN);
        if slots_taken(&dialed) && self.close_idle(&BTreeSet::new()) > 0 {
            dialed = do_dial(false);
        }
        if slots_taken(&dialed) && !addr_ptrs.is_empty() {
            eprintln!(
                "membership_allocation_client: no free connection for {peer_id}; dialing past the limit"
            );
            dialed = do_dial(true);
        }
        if !dialed.ok {
            return Reply::failure(format!("protocolRequest: dial failed: {}", dialed.error));
        }
        let stream_id = dialed.value.as_u64().unwrap_or(0);
        if stream_id == 0 {
            return Reply::failure("protocolRequest: dial returned no stream");
        }

        let written = self.with_context(
            "Failed to write LP to stream",
            CALL_WAIT_MS,
            None,
            |ctx, ud| unsafe {
                mac_libp2p_stream_write_lp(
                    ctx,
                    stream_id,
                    if body.is_empty() {
                        std::ptr::null()
                    } else {
                        body.as_ptr()
                    },
                    body.len(),
                    ud,
                )
            },
        );
        if !written.ok {
            self.release_stream(stream_id);
            return Reply::failure(format!("protocolRequest: write failed: {}", written.error));
        }

        let answered = self.with_context(
            "Failed to read LP from stream",
            wait_ms,
            None,
            |ctx, ud| unsafe { mac_libp2p_stream_read_lp(ctx, stream_id, READ_MAX_BYTES, ud) },
        );
        self.release_stream(stream_id);
        if !answered.ok {
            return Reply::failure(format!("protocolRequest: read failed: {}", answered.error));
        }
        Reply::success(json!({ "responseB64": answered.value }))
    }
}

struct AskingGuard<'a> {
    node: &'a OwnNode,
    peer: String,
}

impl<'a> AskingGuard<'a> {
    fn new(node: &'a OwnNode, peer: String) -> Self {
        let mut k = node.keep.lock().unwrap_or_else(|e| e.into_inner());
        *k.asking.entry(peer.clone()).or_insert(0) += 1;
        Self { node, peer }
    }
}

impl Drop for AskingGuard<'_> {
    fn drop(&mut self) {
        let mut k = self.node.keep.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(count) = k.asking.get_mut(&self.peer) {
            if *count <= 1 {
                k.asking.remove(&self.peer);
            } else {
                *count -= 1;
            }
        }
    }
}

fn new_private_key() -> Reply {
    let reply = await_call(
        "Failed to generate private key",
        CALL_WAIT_MS,
        None,
        |ud| unsafe { mac_libp2p_new_private_key(ud) },
    );
    if reply.ok
        && reply
            .value
            .as_str()
            .is_none_or(|s| s.is_empty())
    {
        return Reply::failure("Failed to generate private key: empty key");
    }
    reply
}

static NODE: OnceLock<OwnNode> = OnceLock::new();

fn own_node() -> &'static OwnNode {
    NODE.get_or_init(OwnNode::new)
}

fn string_arg<'a>(args: &'a Value, index: usize) -> &'a str {
    args.as_array()
        .and_then(|a| a.get(index))
        .and_then(Value::as_str)
        .unwrap_or("")
}

fn dispatch(method: &str, args: &Value, wait_ms: i64) -> Reply {
    match method {
        "createNode" => {
            let mut config = args
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .unwrap_or_else(|| json!({}));
            if let Some(s) = config.as_str() {
                config = match serde_json::from_str(s) {
                    Ok(v) => v,
                    Err(_) => return Reply::failure("invalid config: not a JSON object"),
                };
            }
            if !config.is_object() {
                return Reply::failure("invalid config: not a JSON object");
            }
            own_node().create(&config)
        }
        "start" => own_node().start(),
        "destroyNode" => own_node().destroy(),
        "peerInfo" => own_node().peer_info(),
        "connectedPeers" => {
            let dir = args
                .as_array()
                .and_then(|a| a.first())
                .and_then(Value::as_i64)
                .unwrap_or(-1);
            own_node().connected_peers(dir)
        }
        "discoRegisterInterest" => own_node().register_interest(string_arg(args, 0)),
        "discoLookup" => own_node().lookup(string_arg(args, 0), string_arg(args, 1), wait_ms),
        "protocolRequest" => {
            let mut blob = args
                .as_array()
                .and_then(|a| a.first())
                .cloned()
                .unwrap_or_else(|| args.clone());
            if let Some(s) = blob.as_str() {
                blob = match serde_json::from_str(s) {
                    Ok(v) => v,
                    Err(_) => return Reply::failure("protocolRequest: invalid JSON object arg"),
                };
            }
            own_node().request(&blob)
        }
        "newPrivateKey" => new_private_key(),
        _ => Reply::failure("unknown method"),
    }
}

#[no_mangle]
pub unsafe extern "C" fn allocation_node_call(
    method: *const c_char,
    args_json: *const c_char,
    wait_ms: i64,
) -> *mut c_char {
    let name = if method.is_null() {
        ""
    } else {
        unsafe { CStr::from_ptr(method) }.to_str().unwrap_or("")
    };
    let raw_args = if args_json.is_null() {
        "null"
    } else {
        unsafe { CStr::from_ptr(args_json) }
            .to_str()
            .unwrap_or("null")
    };
    let reply = match serde_json::from_str::<Value>(raw_args) {
        Ok(args) => dispatch(name, &args, wait_ms),
        Err(_) => Reply::failure("args are not JSON"),
    };
    let envelope = json!({
        "success": reply.ok,
        "value": reply.value,
        "error": reply.error,
    })
    .to_string();
    let clean = envelope.replace('\0', " ");
    CString::new(clean)
        .map(CString::into_raw)
        .unwrap_or(std::ptr::null_mut())
}

#[no_mangle]
pub unsafe extern "C" fn allocation_node_free(reply: *mut c_char) {
    if !reply.is_null() {
        drop(unsafe { CString::from_raw(reply) });
    }
}
