# membership_allocation_client_module for Logos Core

The Logos Core port of the RLN membership allocation client. It asks an allocator, over libp2p, to
register an RLN membership for an identity commitment. It is built with the Rust SDK. Upstream's
`../rust-lib/src/client.rs` and `node.rs` are compiled in as they are; [`../README.md`](../README.md)
describes what they do.

## Build and test

```sh
nix build 'git+file:///path/to/logos-membership-allocation-client-module?dir=logos_module'
nix flake check 'git+file:///path/to/logos-membership-allocation-client-module?dir=logos_module'
```

| Output | What |
|---|---|
| `membership-allocation-client-module` (default) | `lib/liblogos_membership_allocation_client_module.{dylib,so}`, the contract, the configuration schema, its declaration and the export lists |
| `membership-allocation-client-crate` | The crate's library. Its unit tests run in the build |
| `libp2p-cbind` | nim-libp2p's C binding, linked into the library |

| Check | What |
|---|---|
| `membership-allocation-client-hosted` | The module in a Module Host under a Runtime: the key and peer id across a restart, the typed failures without a network, and destroy |
| `membership-allocation-client-conform` | `lcn-conform` against the library |
| `membership-allocation-client-binary-check` | The exports and what the library links |

No check reaches an allocator or an auth provider.

## Contract

`membership_allocation_client_module.cddl`:

| Method | What it does |
|---|---|
| `request` | Asks an allocator for a membership. `granted`, or `failed` with a `kind` to branch on |
| `discover` | The allocators that advertise a (registry, auth type) pair now |
| `peer_id` | The peer id allocators see |

A failed allocation is a normal response with `status: "failed"`, not a call error.

## Configuration

`membership_allocation_client_module_configuration.cddl`. Both fields are optional:

| Field | Meaning | Default |
|---|---|---|
| `default_bootstrap_peers` | `/…/p2p/<peerId>` multiaddrs, used when a call gives none. A call's empty list means none | none |
| `log_level` | `error`, `warn`, `info` or `debug`, on standard error | `warn` |

The module needs a state directory. Its libp2p key is `allocation_node.key` there, mode 0600, so the
peer id stays the same after a restart. Treat the file as a secret.

## Permissions

`discover` and `peer_id` call no other module, and neither does `request` without `auth_provider`.

With `auth_provider` (a module name), `request` finds a ready instance of that module and calls it over a
Runtime route, so the instance needs:

- a Runtime Control grant for `list_modules`, `describe_provider` and `establish_route`;
- on the provider's contract: `establish-route`, and `call` for the auth method.

Without them a request that gives an `auth_type` fails with `auth_failed`. The contract is the one the provider announces; the
module fixes none. lcn-node's policy has no rule for an auth provider, so there you give `auth_payload`
instead, or add the rule.

## Limits

- **A panic ends the process.** The crate is built with `panic = "abort"`. So a panic gives no
  MODULE_ERROR answer, no `report_failure`, no `destroy` and no SDK teardown. Callers get what the Runtime
  gives for a lost host process, and the instance's policy decides on a restart. Memory that is wiped on a
  failure is not wiped then. Always place the module in a process of its own (`hosted_dynamic`): under
  `direct_dynamic` a panic would end logosd.
  No panic prints its message: `init` gives the SDK's panic hook the whole library
  (`HookScope::WholeLibrary`), so a panic on any of its threads, nim-libp2p's callbacks included,
  writes its location and a fixed text.
- **A cancelled or stopped call leaves its libp2p work running.** Four workers run the blocking calls
  and 64 more calls may wait. `_destroy` does not wait for a running one (`DestroyPolicy::Detach`): a DHT
  lookup can be stuck for long. It ends with the process.
- **One instance per process.** The libp2p node and the log level are process-wide.
- **`auth_payload` and `auth_args_json` are not marked `_sensitive`** in the contract, so the SDK does not
  wipe them.
