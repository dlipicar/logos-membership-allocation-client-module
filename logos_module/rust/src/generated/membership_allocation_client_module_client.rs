// membership_allocation_client_module_client.rs: typed consumer client for module membership_allocation_client_module, rendered by logos-sdk-gen
// from description format version 1. A sibling of membership_allocation_client_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::membership_allocation_client_module_types as t__;
use ::logos_sdk as sdk__;

/// Typed consumer client over a materialized [`sdk__::consumer::Route`].
#[derive(Clone, Debug)]
pub struct Client {
    route: sdk__::consumer::Route,
}

#[rustfmt::skip]
impl Client {
    /// Wraps a materialized route.
    pub fn new(route: sdk__::consumer::Route) -> Self { Self { route } }

    /// Borrows the underlying route handle.
    pub fn route(&self) -> &sdk__::consumer::Route { &self.route }

    /// Blocking call to `discover` (`membership_alloc.discover`).
    pub fn discover(&self, request: &t__::membership_alloc::DiscoverRequest) -> ::core::result::Result<t__::membership_alloc::DiscoverResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_alloc::DiscoverRequest, t__::membership_alloc::DiscoverResponse>("discover", request, false, false)
    }

    /// Asynchronous future call to `discover` (`membership_alloc.discover`).
    pub fn discover_async(&self, request: &t__::membership_alloc::DiscoverRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_alloc::DiscoverResponse> {
        self.route.call_async_typed::<t__::membership_alloc::DiscoverRequest, t__::membership_alloc::DiscoverResponse>("discover", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `discover` (`membership_alloc.discover`).
    pub fn prepare_discover(&self, request: &t__::membership_alloc::DiscoverRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_alloc::DiscoverResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_alloc::DiscoverRequest, t__::membership_alloc::DiscoverResponse>("discover", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `peer_id` (`membership_alloc.peer_id`).
    pub fn peer_id(&self, request: &t__::membership_alloc::PeerIdRequest) -> ::core::result::Result<t__::membership_alloc::PeerIdResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_alloc::PeerIdRequest, t__::membership_alloc::PeerIdResponse>("peer_id", request, false, false)
    }

    /// Asynchronous future call to `peer_id` (`membership_alloc.peer_id`).
    pub fn peer_id_async(&self, request: &t__::membership_alloc::PeerIdRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_alloc::PeerIdResponse> {
        self.route.call_async_typed::<t__::membership_alloc::PeerIdRequest, t__::membership_alloc::PeerIdResponse>("peer_id", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `peer_id` (`membership_alloc.peer_id`).
    pub fn prepare_peer_id(&self, request: &t__::membership_alloc::PeerIdRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_alloc::PeerIdResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_alloc::PeerIdRequest, t__::membership_alloc::PeerIdResponse>("peer_id", request, timeout_ms, false, false, on_done)
    }

    /// Blocking call to `request` (`membership_alloc.request`).
    pub fn request(&self, request: &t__::membership_alloc::RequestRequest) -> ::core::result::Result<t__::membership_alloc::RequestResponse, sdk__::failure::Failure> {
        self.route.call_typed::<t__::membership_alloc::RequestRequest, t__::membership_alloc::RequestResponse>("request", request, false, false)
    }

    /// Asynchronous future call to `request` (`membership_alloc.request`).
    pub fn request_async(&self, request: &t__::membership_alloc::RequestRequest, timeout_ms: ::core::option::Option<u64>) -> sdk__::consumer::AsyncCall<t__::membership_alloc::RequestResponse> {
        self.route.call_async_typed::<t__::membership_alloc::RequestRequest, t__::membership_alloc::RequestResponse>("request", request, timeout_ms, false, false)
    }

    /// Prepares an asynchronous callback call to `request` (`membership_alloc.request`).
    pub fn prepare_request(&self, request: &t__::membership_alloc::RequestRequest, timeout_ms: ::core::option::Option<u64>, on_done: impl ::core::ops::FnOnce(::core::result::Result<t__::membership_alloc::RequestResponse, sdk__::failure::Failure>) + Send + 'static) -> ::core::result::Result<sdk__::consumer::PreparedCall, sdk__::failure::Failure> {
        self.route.prepare_typed::<t__::membership_alloc::RequestRequest, t__::membership_alloc::RequestResponse>("request", request, timeout_ms, false, false, on_done)
    }

}
