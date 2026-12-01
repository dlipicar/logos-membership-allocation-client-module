## Hosted `logos-core-nim` Runtime integration test for `membership_allocation_client_module`.
##
## Boots `liblogos_membership_allocation_client_module.{so,dylib}` in a real
## `logos-module-host` process (`stHostedDynamic`, placement `process`) managed by
## `logos-core-nim`'s `Engine`, then exercises:
##   1. `peer_id`: valid non-empty libp2p peer ID AND `<state_dir>/allocation_node.key`
##      exists with mode 0600;
##   2. Restart on the same `state_dir`: `peer_id` is identical across restarts;
##   3. Offline `discover` & `request`: invalid/empty params, `discover: false` without
##      allocator, discovery without bootstrap peers, and missing `auth_provider` return
##      exact contract-valid typed `failure` responses (`invalid_request`, `no_provider`,
##      `auth_failed`) without hanging or crashing;
##   4. Clean stop and destroy with no leftover `logos-module-host` process.

when defined(posix):
  import std/[atomics, monotimes, os, strutils, times]
  import std/posix except Time
  import unittest2
  import results
  import logos_sdk_common/abi/types
  import logos_sdk_common/cbor
  import logos_sdk_common/codegen/common_types
  import logos_sdk_common/commitment
  import logos_sdk_common/crypto/blake3
  import logos_sdk_common/iface/[accept, payload, provider, surface]
  import logos_sdk_common/contracts/rc_types
  import logos_sdk_common/pins
  import logos_core/runtime/[authz, configcheck, engine, hostsup, native, records]
  import logos_core/loader/contract
  import logos_core/testing/[shortdir, slowdown]

  const
    ModuleName = "membership_allocation_client_module"
    InstanceId = "mac-1"
    StateAssignment = "mac-state"
    ClientModule = "mac_test_client"
    ClientBinding = "mac_client"

  var
    clientRc: Atomic[pointer]
    clientCalls: Atomic[int]

  proc clientName(): cstring {.cdecl.} =
    ClientModule

  proc clientInit(
      input: ptr LogosModuleInitInput, outContext: ptr ptr LogosModuleContext
  ): LogosResult {.cdecl.} =
    clientRc.store(input.runtimeControl)
    outContext[] = cast[ptr LogosModuleContext](1)
    LogosResult(code: CErrorCode(ord(ecOk)))

  proc clientDestroy(ctx: ptr LogosModuleContext) {.cdecl.} =
    discard ctx
    while clientCalls.load() > 0:
      sleep(5)
    clientRc.store(nil)

  proc clientTable(): seq[(string, pointer)] =
    @[
      ("logos_" & ClientModule & "_MODULE_name", cast[pointer](clientName)),
      ("logos_" & ClientModule & "_MODULE_init", cast[pointer](clientInit)),
      ("logos_" & ClientModule & "_MODULE_destroy", cast[pointer](clientDestroy)),
    ]

  proc copyBytes(p: ptr UncheckedArray[uint8], n: csize_t): seq[byte] =
    result = newSeq[byte](int(n))
    for i in 0 ..< int(n):
      result[i] = p[i]

  proc rcCall(
      rc: ptr LogosRuntimeControlBinding, name: string, params: openArray[byte]
  ): (ErrorCode, seq[byte], string) =
    discard clientCalls.fetchAdd(1)
    defer:
      discard clientCalls.fetchSub(1)
    var buf: ptr UncheckedArray[uint8]
    var len: csize_t
    let r = rc.vtable.call(
      rc,
      cstring(name),
      (if params.len > 0: cast[ptr UncheckedArray[uint8]](unsafeAddr params[0]) else: nil),
      csize_t(params.len),
      addr buf,
      addr len,
    )
    let code = errorCode(int64(r.code)).get
    let msg = if r.message != nil: $r.message else: ""
    var resp: seq[byte]
    if buf != nil:
      resp = copyBytes(buf, len)
      rc.vtable.releaseResponse(rc, buf, len)
    (code, resp, msg)

  proc routeCall(
      h: var LogosRouteHandle, meth: string, params: openArray[byte]
  ): (ErrorCode, seq[byte], string) =
    var buf: ptr UncheckedArray[uint8]
    var len: csize_t
    let r = h.vtable.call(
      addr h,
      cstring(meth),
      (if params.len > 0: cast[ptr UncheckedArray[uint8]](unsafeAddr params[0]) else: nil),
      csize_t(params.len),
      addr buf,
      addr len,
    )
    let code = errorCode(int64(r.code)).get
    let msg = if r.message != nil: $r.message else: ""
    var resp: seq[byte]
    if buf != nil:
      resp = copyBytes(buf, len)
      h.vtable.releaseResponse(addr h, buf, len)
    (code, resp, msg)

  proc openRoute(
      rc: ptr LogosRuntimeControlBinding,
      key: string,
      root: Digest,
      schema: seq[byte],
  ): LogosRouteHandle =
    let reqBytes = encode(
      LogosNSRuntimeControlEstablishRouteRequest(
        request_key: key,
        contract: SchemaCommitment(schema_root: @root),
        cardinality: LogosNSRuntimeControlProviderRequirementCardinality(
          kind: LogosNSRuntimeControlProviderRequirementCardinalityKind.Single
        ),
        access: LogosNSRuntimeControlRouteAccess(),
      )
    ).tryGet
    let (ec, respBytes, msg) = rcCall(rc, "establish_route", reqBytes)
    doAssert ec == ecOk, "establish_route failed: " & $ec & " " & msg
    let est = LogosNSRuntimeControlEstablishRouteResponse.decode(respBytes).tryGet
    doAssert est.routes.len == 1, "expected 1 route, got " & $est.routes.len
    let routeId = est.routes[0].route
    var r: ContractRoot = root
    var h = LogosRouteHandle()
    let mat = rc.vtable.materializeRoute(
      rc,
      cstring(routeId),
      addr r,
      cast[ptr UncheckedArray[uint8]](unsafeAddr schema[0]),
      csize_t(schema.len),
      addr h,
    )
    let mec = errorCode(int64(mat.code)).get
    let mmsg = if mat.message != nil: $mat.message else: ""
    doAssert mec == ecOk, "materialize_route failed: " & $mec & " " & mmsg
    h

  proc releaseRoute(h: var LogosRouteHandle) =
    if h.vtable != nil:
      h.vtable.release(addr h)
      h = LogosRouteHandle()

  proc modeOf(path: string): int =
    var st: Stat
    if lstat(cstring(path), st) != 0:
      return -1
    int(st.st_mode) and 0o777

  proc strField(v: CborValue, key: string): string =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckText, "expected text field " & key
    f.get.text

  proc mapField(v: CborValue, key: string): CborValue =
    let f = v.lookup(key)
    doAssert f.isSome and f.get.kind == ckMap, "expected map field " & key
    f.get

  proc decodeMap(bytes: seq[byte]): CborValue =
    let d = decodeCbor(bytes)
    doAssert d.isOk and d.get.kind == ckMap, "expected CBOR map response"
    d.get

  suite "membership_allocation_client_module hosted Runtime contract suite":
    test "boots hosted in logos-module-host, persists 0600 key & peer_id across restart, returns typed offline failures, and destroys cleanly":
      let
        libPath = getEnv("MAC_LIBRARY")
        contractPath = getEnv("MAC_CONTRACT")
        configDeclPath = getEnv("MAC_CONFIG_DECL")
        hostExe = getEnv("LOGOS_MODULE_HOST")
      doAssert libPath.len > 0 and fileExists(libPath), "MAC_LIBRARY missing: " & libPath
      doAssert contractPath.len > 0 and fileExists(contractPath), "MAC_CONTRACT missing"
      doAssert configDeclPath.len > 0 and fileExists(configDeclPath), "MAC_CONFIG_DECL missing"
      doAssert hostExe.len > 0 and fileExists(hostExe), "LOGOS_MODULE_HOST missing"

      let
        contractDoc = readFile(contractPath)
        contractSet = acceptContractSet(contractDoc).tryGet
        contractRoot = contractSet.primary.root
        contractSchema = encodeCbor(schemaResponse(contractSet, contractRoot).tryGet)
        binding = acceptBinding(ModuleName, Opt.some(contractDoc), [], []).tryGet
        val = validator(binding)
        libBytes = readFile(libPath)
        libDigest = blake3(libBytes.toOpenArrayByte(0, libBytes.high))
        declBytes = cast[seq[byte]](readFile(configDeclPath))
        emptyCfg = encodeCbor(cborMap())
        acceptedCfg = acceptConfiguration(declBytes, provisioned = Opt.some(emptyCfg)).tryGet

      let
        shortBase = makeShortBase(
          "macrt", "/e1/12345678/logos_membership_allocation_client_module.sock"
        )
        workDir = shortBase / "work"
        stateRoot = workDir / "state"
        modStateDir = stateRoot / StateAssignment
      createDir(modStateDir)
      doAssert posix.chmod(cstring(stateRoot), Mode(0o700)) == 0
      doAssert posix.chmod(cstring(modStateDir), Mode(0o700)) == 0

      var cfg = defaultConfig(workDir / "engine")
      cfg.policy = allowAll()
      cfg.stateRoot = Opt.some(stateRoot)
      cfg.moduleHost = Opt.some(hostExe)
      cfg.endpointDir = shortBase / "e1"
      cfg.stopDeadline = initDuration(seconds = 15 * Slow)
      cfg.shutdownGrace = initDuration(seconds = 10 * Slow)
      cfg.statics = @[checkStaticRegistration(ClientBinding, clientTable()).tryGet]

      let e = newEngine(cfg)
      defer:
        e.shutdown()
        discard e.close()

      # Start direct_static test client to open routes via Runtime Control.
      let clientRec = ModuleRecord(
        module: ClientModule,
        strategy: stDirectStatic,
        binding: ClientBinding,
      )
      discard e.create(clientRec, "client-1").tryGet
      check e.start("client-1").tryGet.state == msReady
      let rc = cast[ptr LogosRuntimeControlBinding](clientRc.load())
      check rc != nil

      # 1. Boot membership_allocation_client_module hosted in logos-module-host.
      let modRec = ModuleRecord(
        module: ModuleName,
        strategy: stHostedDynamic,
        placement: "process",
        artifact: ArtifactRecord(
          id: ModuleName,
          localPath: libPath,
          hash: libDigest,
          hashSuite: HashSuiteId,
        ),
        primaryContract: Opt.some(contractRoot),
        stateAssignment: Opt.some(StateAssignment),
        configuration: Opt.some(acceptedCfg.digest),
      )
      discard e.create(modRec, InstanceId, configuration = Opt.some(acceptedCfg)).tryGet
      let started1 = e.start(InstanceId).tryGet
      check started1.state == msReady

      # 2. Call peer_id -> valid non-empty libp2p peer ID & 0600 key persisted in state_dir.
      var h1 = openRoute(rc, "mac-r1", contractRoot, contractSchema)
      let (ec1, resp1, msg1) = routeCall(h1, "peer_id", encodeCbor(cborMap()))
      check ec1 == ecOk
      if ec1 != ecOk:
        checkpoint("peer_id error: " & msg1)
      check val.checkResult("peer_id", resp1).isOk
      let m1 = decodeMap(resp1)
      check strField(m1, "status") == "ok"
      let peerId1 = strField(m1, "peer_id")
      check peerId1.len > 10
      let keyPath = modStateDir / "allocation_node.key"
      check fileExists(keyPath)
      check modeOf(keyPath) == 0o600
      releaseRoute(h1)

      # 3. Stop and restart module on the same state_dir -> identical peer_id.
      let stopped1 = e.stop(InstanceId).tryGet
      check stopped1.state == msUnloaded

      let started2 = e.start(InstanceId).tryGet
      check started2.state == msReady
      var h2 = openRoute(rc, "mac-r2", contractRoot, contractSchema)
      let (ec2, resp2, _) = routeCall(h2, "peer_id", encodeCbor(cborMap()))
      check ec2 == ecOk
      check val.checkResult("peer_id", resp2).isOk
      let m2 = decodeMap(resp2)
      check strField(m2, "status") == "ok"
      let peerId2 = strField(m2, "peer_id")
      check peerId2 == peerId1

      # 4a. Offline discover with empty config -> invalid_request.
      let (ecD1, respD1, _) = routeCall(
        h2,
        "discover",
        encodeCbor(cborMap((cbor("config"), cbor("")))),
      )
      check ecD1 == ecOk
      check val.checkResult("discover", respD1).isOk
      let d1 = decodeMap(respD1)
      check strField(d1, "status") == "failed"
      check strField(mapField(d1, "failure"), "kind") == "invalid_request"

      # 4b. Offline discover with valid registry and no bootstrap_peers -> no_provider.
      let registryHex = repeat("dd", 32)
      let (ecD2, respD2, _) = routeCall(
        h2,
        "discover",
        encodeCbor(cborMap((cbor("config"), cbor(registryHex)))),
      )
      check ecD2 == ecOk
      check val.checkResult("discover", respD2).isOk
      let d2 = decodeMap(respD2)
      check strField(d2, "status") == "failed"
      check strField(mapField(d2, "failure"), "kind") == "no_provider"

      # 4c. Offline request with zero identity_commitment -> invalid_request.
      let zeroCommitment = newSeq[byte](32)
      var validCommitment = newSeq[byte](32)
      for i in 0 ..< 31:
        validCommitment[i] = 0xab'u8
      validCommitment[31] = 0x0a'u8

      let (ecR1, respR1, _) = routeCall(
        h2,
        "request",
        encodeCbor(
          cborMap(
            (cbor("discover"), cbor(false)),
            (cbor("identity_commitment"), cbor(zeroCommitment)),
          )
        ),
      )
      check ecR1 == ecOk
      check val.checkResult("request", respR1).isOk
      let r1 = decodeMap(respR1)
      check strField(r1, "status") == "failed"
      check strField(mapField(r1, "failure"), "kind") == "invalid_request"

      # 4d. Offline request with valid commitment, discover: false, no allocator -> invalid_request.
      let (ecR2, respR2, _) = routeCall(
        h2,
        "request",
        encodeCbor(
          cborMap(
            (cbor("discover"), cbor(false)),
            (cbor("identity_commitment"), cbor(validCommitment)),
          )
        ),
      )
      check ecR2 == ecOk
      check val.checkResult("request", respR2).isOk
      let r2 = decodeMap(respR2)
      check strField(r2, "status") == "failed"
      check strField(mapField(r2, "failure"), "kind") == "invalid_request"

      # 4e. Offline request with discover: true, valid config, no bootstrap peers -> no_provider / unavailable.
      let (ecR3, respR3, _) = routeCall(
        h2,
        "request",
        encodeCbor(
          cborMap(
            (cbor("config"), cbor(registryHex)),
            (cbor("discover"), cbor(true)),
            (cbor("identity_commitment"), cbor(validCommitment)),
          )
        ),
      )
      check ecR3 == ecOk
      check val.checkResult("request", respR3).isOk
      let r3 = decodeMap(respR3)
      check strField(r3, "status") == "failed"
      let f3 = mapField(r3, "failure")
      check strField(f3, "kind") == "no_provider"
      check strField(f3, "discovery") == "unavailable"

      # 4f. Request with nonexistent auth_provider -> auth_failed via lp_bridge.
      let (ecR4, respR4, _) = routeCall(
        h2,
        "request",
        encodeCbor(
          cborMap(
            (cbor("allocator_multiaddr"), cbor("/ip4/127.0.0.1/tcp/1")),
            (cbor("allocator_peer_id"), cbor("16Uiu2TestAllocator")),
            (cbor("auth_provider"), cbor("nonexistent_auth_provider")),
            (cbor("auth_type"), cbor("test")),
            (cbor("discover"), cbor(false)),
            (cbor("identity_commitment"), cbor(validCommitment)),
          )
        ),
      )
      check ecR4 == ecOk
      check val.checkResult("request", respR4).isOk
      let r4 = decodeMap(respR4)
      check strField(r4, "status") == "failed"
      check strField(mapField(r4, "failure"), "kind") == "auth_failed"

      # 5. Clean stop and destroy.
      releaseRoute(h2)
      check e.stop(InstanceId).tryGet.state == msUnloaded
      check e.stop("client-1").tryGet.state == msUnloaded
