//! `membership_allocation_client_module` as a native Logos Core Rust SDK (`logos-sdk`) cdylib.
//!
//! Reuses the upstream `rust-lib/src/{client,node}.rs` logic unchanged and wires:
//! - `logos_module`: Logos Core confined async provider (`_MODULE_async_api`), configuration,
//!   typed CBOR contract, and blocking lane (`workers: 4`, `DestroyPolicy::Detach`).
//! - `own_node`: Embedded `vacp2p/nim-libp2p` `cbind` static library shim (zero `libstdc++`).
//! - `lp_bridge`: `extern "C"` `lp_*` hooks bridging `paymaster_lp`'s `authProvider` calls
//!   over `logos_sdk::consumer::RouteSet`.

pub(crate) use paymaster_lp as lp;

#[path = "../../../rust-lib/src/client.rs"]
pub mod client;

#[path = "../../../rust-lib/src/node.rs"]
pub mod node;

pub mod logos_module;
pub mod lp_bridge;

#[cfg(not(test))]
pub mod own_node;
