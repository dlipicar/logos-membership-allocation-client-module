#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#include <libp2p.h>

/* Rust-side settlement callbacks (internal to the cdylib). */
extern void mac_rs_on_done(void* ud, int code, const char* msg);
extern void mac_rs_on_key(void* ud, int code, const uint8_t* data, size_t len, const char* msg);
extern void mac_rs_on_created(void* ud, int code, void* ctx, const char* msg);
extern void mac_rs_on_peers_begin(void* ud, int code, const char* msg);
extern void mac_rs_on_peers_push(void* ud, const char* data, size_t len);
extern void mac_rs_on_peers_finish(void* ud);
extern void mac_rs_on_peer_info_begin(void* ud, int code, const char* peer_id, size_t peer_id_len, const char* msg);
extern void mac_rs_on_peer_info_addr(void* ud, const char* data, size_t len);
extern void mac_rs_on_peer_info_finish(void* ud);
extern void mac_rs_on_dialed(void* ud, int code, uint64_t stream_id, const char* msg);
extern void mac_rs_on_read(void* ud, int code, const uint8_t* data, size_t len, const char* msg);
extern void mac_rs_on_records_begin(void* ud, int code, const char* msg);
extern void mac_rs_on_records_peer(void* ud, const char* peer_id, size_t peer_id_len, uint64_t seq_no);
extern void mac_rs_on_records_addr(void* ud, const char* addr, size_t addr_len);
extern void mac_rs_on_records_service(
    void* ud,
    const char* id,
    size_t id_len,
    const uint8_t* data,
    size_t data_len
);
extern void mac_rs_on_records_finish(void* ud);

static void cb_done(int code, const bool* ignored, const char* message, void* ud) {
    (void)ignored;
    mac_rs_on_done(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), message);
}

static void cb_key(int code, const NimFfiBytes* key, const char* message, void* ud) {
    const uint8_t* data = (key && key->data) ? key->data : NULL;
    size_t len = key ? key->len : 0;
    mac_rs_on_key(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), data, len, message);
}

static void cb_created(int code, LibP2PCtx* ctx, const char* message, void* ud) {
    mac_rs_on_created(ud, code == NIMFFI_RET_OK ? 0 : (code == 0 ? 1 : code), (void*)ctx, message);
}

static void cb_peers(int code, const PeersResponse* peers, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    mac_rs_on_peers_begin(ud, ok, message);
    if (ok == 0 && peers && peers->peerIds.data) {
        for (size_t i = 0; i < peers->peerIds.len; ++i) {
            NimFfiStr s = peers->peerIds.data[i];
            mac_rs_on_peers_push(ud, s.data ? s.data : "", s.data ? s.len : 0);
        }
    }
    mac_rs_on_peers_finish(ud);
}

static void cb_peer_info(int code, const PeerInfoResponse* info, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    const char* pid = (ok == 0 && info && info->peerId.data) ? info->peerId.data : "";
    size_t pid_len = (ok == 0 && info && info->peerId.data) ? info->peerId.len : 0;
    mac_rs_on_peer_info_begin(ud, ok, pid, pid_len, message);
    if (ok == 0 && info && info->addrs.data) {
        for (size_t i = 0; i < info->addrs.len; ++i) {
            NimFfiStr s = info->addrs.data[i];
            mac_rs_on_peer_info_addr(ud, s.data ? s.data : "", s.data ? s.len : 0);
        }
    }
    mac_rs_on_peer_info_finish(ud);
}

static void cb_dialed(int code, const DialResponse* dialed, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    uint64_t sid = (ok == 0 && dialed) ? dialed->streamId : 0;
    mac_rs_on_dialed(ud, ok, sid, message);
}

static void cb_read(int code, const ReadResponse* read, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    const uint8_t* data = (ok == 0 && read && read->data.data) ? read->data.data : NULL;
    size_t len = (ok == 0 && read) ? read->data.len : 0;
    mac_rs_on_read(ud, ok, data, len, message);
}

static void cb_records(int code, const ExtendedRecordsResponse* found, const char* message, void* ud) {
    int ok = (code == NIMFFI_RET_OK) ? 0 : (code == 0 ? 1 : code);
    mac_rs_on_records_begin(ud, ok, message);
    if (ok == 0 && found && found->records.data) {
        for (size_t i = 0; i < found->records.len; ++i) {
            const ExtendedPeerRecordEntry* rec = &found->records.data[i];
            mac_rs_on_records_peer(
                ud,
                rec->peerId.data ? rec->peerId.data : "",
                rec->peerId.data ? rec->peerId.len : 0,
                rec->seqNo
            );
            if (rec->addrs.data) {
                for (size_t j = 0; j < rec->addrs.len; ++j) {
                    NimFfiStr a = rec->addrs.data[j];
                    mac_rs_on_records_addr(ud, a.data ? a.data : "", a.data ? a.len : 0);
                }
            }
            if (rec->services.data) {
                for (size_t j = 0; j < rec->services.len; ++j) {
                    const ServiceInfoEntry* svc = &rec->services.data[j];
                    mac_rs_on_records_service(
                        ud,
                        svc->id.data ? svc->id.data : "",
                        svc->id.data ? svc->id.len : 0,
                        svc->data.data,
                        svc->data.len
                    );
                }
            }
        }
    }
    mac_rs_on_records_finish(ud);
}

typedef struct {
    const char* peer_id;
    const char* const* addrs;
    size_t addrs_len;
} MacBootstrapPeer;

int mac_libp2p_create(
    const MacBootstrapPeer* peers,
    size_t peers_len,
    const uint8_t* priv_key,
    size_t priv_key_len,
    int64_t max_connections,
    void* ud
) {
    BootstrapNode* nodes = NULL;
    NimFfiStr** addr_arrays = NULL;
    if (peers_len > 0) {
        nodes = (BootstrapNode*)calloc(peers_len, sizeof(BootstrapNode));
        addr_arrays = (NimFfiStr**)calloc(peers_len, sizeof(NimFfiStr*));
        if (!nodes || !addr_arrays) {
            free(nodes);
            free(addr_arrays);
            return -1;
        }
        for (size_t i = 0; i < peers_len; ++i) {
            nodes[i].peerId = nimffi_str(peers[i].peer_id ? peers[i].peer_id : "");
            if (peers[i].addrs_len > 0) {
                addr_arrays[i] = (NimFfiStr*)calloc(peers[i].addrs_len, sizeof(NimFfiStr));
                if (!addr_arrays[i]) {
                    for (size_t k = 0; k < i; ++k) free(addr_arrays[k]);
                    free(addr_arrays);
                    free(nodes);
                    return -1;
                }
                for (size_t j = 0; j < peers[i].addrs_len; ++j) {
                    addr_arrays[i][j] = nimffi_str(peers[i].addrs[j] ? peers[i].addrs[j] : "");
                }
            }
            nodes[i].multiaddrs.data = addr_arrays[i];
            nodes[i].multiaddrs.len = peers[i].addrs_len;
        }
    }

    NimFfiStr listen[1];
    listen[0] = nimffi_str("/ip4/127.0.0.1/tcp/0");

    Libp2pConfig cfg;
    memset(&cfg, 0, sizeof(cfg));
    cfg.logLevel = LOG_LEVEL_WARN;
    cfg.addrs.data = listen;
    cfg.addrs.len = 1;
    cfg.mountKad = true;
    cfg.mountServiceDiscovery = true;
    cfg.serviceDiscoveryMode = SERVICE_DISCOVERY_MODE_CLIENT;
    cfg.serviceDiscoveryDisableXprPublishing = true;
    cfg.muxer = MUXER_TYPE_MPLEX;
    cfg.transport = TRANSPORT_TYPE_TCP;
    cfg.bootstrapNodes.data = nodes;
    cfg.bootstrapNodes.len = peers_len;
    cfg.privKey.data = (priv_key_len > 0) ? (uint8_t*)priv_key : NULL;
    cfg.privKey.len = priv_key_len;
    cfg.maxConnections = max_connections;
    cfg.maxConnsPerPeer = 1;
    cfg.natExplicitIp = nimffi_str("");

    int rc = libp2p_ctx_create(&cfg, &cb_created, ud);

    if (addr_arrays) {
        for (size_t i = 0; i < peers_len; ++i) free(addr_arrays[i]);
        free(addr_arrays);
    }
    free(nodes);
    return rc;
}

int mac_libp2p_start(void* ctx, void* ud) {
    return libp2p_ctx_start((LibP2PCtx*)ctx, &cb_done, ud);
}

int mac_libp2p_destroy(void* ctx) {
    int rc = libp2p_ctx_destroy((LibP2PCtx*)ctx);
    return (rc == NIMFFI_RET_OK) ? 0 : (rc == 0 ? 1 : rc);
}

int mac_libp2p_peer_info(void* ctx, void* ud) {
    return libp2p_ctx_peer_info((LibP2PCtx*)ctx, &cb_peer_info, ud);
}

int mac_libp2p_valid_direction(int64_t direction) {
    return (direction == PEER_DIRECTION_INBOUND || direction == PEER_DIRECTION_OUTBOUND) ? 1 : 0;
}

int mac_libp2p_connected_peers(void* ctx, int64_t direction, void* ud) {
    return libp2p_ctx_connected_peers((LibP2PCtx*)ctx, (PeerDirection)direction, &cb_peers, ud);
}

int mac_libp2p_connected_peers_any(void* ctx, void* ud) {
    return libp2p_ctx_connected_peers_any_direction((LibP2PCtx*)ctx, &cb_peers, ud);
}

int mac_libp2p_disconnect(void* ctx, const char* peer_id, void* ud) {
    return libp2p_ctx_disconnect((LibP2PCtx*)ctx, nimffi_str(peer_id ? peer_id : ""), &cb_done, ud);
}

int mac_libp2p_register_interest(void* ctx, const char* service_id, void* ud) {
    return libp2p_ctx_service_disco_register_interest(
        (LibP2PCtx*)ctx,
        nimffi_str(service_id ? service_id : ""),
        &cb_done,
        ud
    );
}

int mac_libp2p_lookup(
    void* ctx,
    const char* service_id,
    const uint8_t* service_data,
    size_t service_data_len,
    void* ud
) {
    LookupRequest query;
    memset(&query, 0, sizeof(query));
    query.serviceId = nimffi_str(service_id ? service_id : "");
    query.serviceData.data = (service_data_len > 0) ? (uint8_t*)service_data : NULL;
    query.serviceData.len = service_data_len;
    return libp2p_ctx_service_disco_lookup((LibP2PCtx*)ctx, &query, &cb_records, ud);
}

int mac_libp2p_dial(
    void* ctx,
    const char* peer_id,
    const char* proto,
    const char* const* addrs,
    size_t addrs_len,
    bool force_dial,
    int64_t timeout_ms,
    void* ud
) {
    NimFfiStr* addr_views = NULL;
    if (addrs_len > 0) {
        addr_views = (NimFfiStr*)calloc(addrs_len, sizeof(NimFfiStr));
        if (!addr_views) return -1;
        for (size_t i = 0; i < addrs_len; ++i) {
            addr_views[i] = nimffi_str(addrs[i] ? addrs[i] : "");
        }
    }
    DialRequest req;
    memset(&req, 0, sizeof(req));
    req.peerId = nimffi_str(peer_id ? peer_id : "");
    req.proto = nimffi_str(proto ? proto : "");
    req.multiaddrs.data = addr_views;
    req.multiaddrs.len = addrs_len;
    req.forceDial = force_dial;
    req.timeoutMs = timeout_ms;
    int rc = libp2p_ctx_dial((LibP2PCtx*)ctx, &req, &cb_dialed, ud);
    free(addr_views);
    return rc;
}

int mac_libp2p_stream_write_lp(
    void* ctx,
    uint64_t stream_id,
    const uint8_t* data,
    size_t data_len,
    void* ud
) {
    StreamWriteRequest req;
    memset(&req, 0, sizeof(req));
    req.streamId = stream_id;
    req.data.data = (data_len > 0) ? (uint8_t*)data : NULL;
    req.data.len = data_len;
    return libp2p_ctx_stream_write_lp((LibP2PCtx*)ctx, &req, &cb_done, ud);
}

int mac_libp2p_stream_read_lp(void* ctx, uint64_t stream_id, int64_t max_size, void* ud) {
    StreamReadLpRequest req;
    memset(&req, 0, sizeof(req));
    req.streamId = stream_id;
    req.maxSize = max_size;
    return libp2p_ctx_stream_read_lp((LibP2PCtx*)ctx, &req, &cb_read, ud);
}

int mac_libp2p_stream_close(void* ctx, uint64_t stream_id, void* ud) {
    return libp2p_ctx_stream_close((LibP2PCtx*)ctx, stream_id, &cb_done, ud);
}

int mac_libp2p_stream_release(void* ctx, uint64_t stream_id, void* ud) {
    return libp2p_ctx_stream_release((LibP2PCtx*)ctx, stream_id, &cb_done, ud);
}

int mac_libp2p_new_private_key(void* ud) {
    NewPrivateKeyRequest req;
    memset(&req, 0, sizeof(req));
    req.scheme = KEY_SCHEME_SECP256K1;
    return libp2p_static_new_private_key(&req, &cb_key, ud);
}
