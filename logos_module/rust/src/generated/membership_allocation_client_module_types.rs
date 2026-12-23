// membership_allocation_client_module_types.rs: the Rust types, codec and schema of the membership_allocation_client_module description,
// rendered by logos-sdk-gen from description format version 1. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

/// The pins the description was described under.
#[rustfmt::skip]
pub static CONTEXT: ::logos_sdk::schema::Context = ::logos_sdk::schema::Context { spec_revision: "513c8faaeac02b35eb091ba41b5ee12f9cb6262e", commitment_model: "logos.commitment-model.2026-10", hash_profile: "logos.hash-profile.2026-08.choice-index", hash_suite: "logos.hash-suite.blake3-256", common_root: [0x10, 0x58, 0xe9, 0xbc, 0x16, 0x4d, 0xcc, 0xb4, 0xad, 0xa7, 0x98, 0xbe, 0xd8, 0x93, 0xd9, 0xf7, 0xf0, 0xdb, 0x70, 0xed, 0x4c, 0x76, 0xfb, 0xa6, 0x09, 0xb9, 0x55, 0x89, 0xa7, 0x2f, 0x0d, 0x8f], c_mapping_revision: 7 };

/// The primary contract's schema root (COMMITMENT §9.1).
#[rustfmt::skip]
pub const PRIMARY_ROOT: [u8; 32] = [0x95, 0x46, 0x43, 0x26, 0x41, 0x1d, 0x26, 0x3c, 0x54, 0x1e, 0x65, 0x65, 0x0b, 0xd4, 0x67, 0xce, 0x03, 0x19, 0x5e, 0x9a, 0xdf, 0x47, 0x53, 0x02, 0xf2, 0xfc, 0x73, 0xdb, 0x0c, 0xea, 0xdc, 0x1f];

/// The module membership_allocation_client_module's exported symbols, by kind, in order (INTERFACE §2.4, §2.6).
#[rustfmt::skip]
pub const EXPORTS: &[(&str, &str)] = &[("name", "logos_membership_allocation_client_module_MODULE_name"), ("init", "logos_membership_allocation_client_module_MODULE_init"), ("destroy", "logos_membership_allocation_client_module_MODULE_destroy"), ("call_surface", "logos_membership_allocation_client_module_MODULE_call_surface"), ("free", "logos_membership_allocation_client_module_MODULE_free"), ("dispatch", "logos_membership_allocation_client_module_MODULE_dispatch"), ("call", "logos_membership_allocation_client_module_CALL_membership_alloc_Discover"), ("call", "logos_membership_allocation_client_module_CALL_membership_alloc_Peer_id"), ("call", "logos_membership_allocation_client_module_CALL_membership_alloc_Request")];

#[rustfmt::skip]
pub mod membership_alloc {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub addrs: ::std::vec::Vec<Multiaddr>,
    pub peer_id: PeerIdStr,
}
impl sdk__::typed::Encode for Candidate { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "addrs"); { let l1__ = &self.addrs; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "peer_id"); sdk__::typed::Encode::encode(&self.peer_id, s__);  } }
impl sdk__::typed::FromValid for Candidate { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { addrs: { let xs1__ = (v__.get("addrs")?).as_array()?; let mut o1__: ::std::vec::Vec<Multiaddr> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Multiaddr as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, peer_id: <PeerIdStr as sdk__::typed::FromValid>::from_valid(v__.get("peer_id")?)?, }) } }
impl sdk__::wipe::Wipe for Candidate { fn wipe(&mut self) { { let l1__ = &mut self.addrs; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.peer_id); } }
impl sdk__::typed::Typed for Candidate { fn schema() -> &'static sdk__::schema::Node { &S__Candidate } }
pub static S__Candidate: sdk__::schema::Node = sdk__::schema::Node::Map(&F__2);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverRequest {
    pub auth_type: ::core::option::Option<sdk__::typed::BoundedText<0, 128>>,
    pub bootstrap_peers: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<0, 256>>>,
    pub config: sdk__::typed::BoundedText<0, 256>,
}
impl sdk__::typed::Encode for DiscoverRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.auth_type.is_some()) + usize::from(self.bootstrap_peers.is_some())); sdk__::cbor::write_text(s__, "config"); sdk__::cbor::write_text(s__, (&self.config).as_str()); if let ::core::option::Option::Some(x1__) = &self.auth_type { sdk__::cbor::write_text(s__, "auth_type"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.bootstrap_peers { sdk__::cbor::write_text(s__, "bootstrap_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } }  } }
impl sdk__::typed::FromValid for DiscoverRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { auth_type: match v__.get("auth_type") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, bootstrap_peers: match v__.get("bootstrap_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<0, 256>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<0, 256>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, config: <sdk__::typed::BoundedText<0, 256>>::new((v__.get("config")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DiscoverRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.auth_type { sdk__::wipe::Wipe::wipe(x1__); } self.auth_type = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.bootstrap_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.bootstrap_peers = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.config); } }
impl sdk__::typed::Typed for DiscoverRequest { fn schema() -> &'static sdk__::schema::Node { &S__DiscoverRequest } }
pub static S__DiscoverRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__7);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoverResponse {
    Failed(DiscoverResponse_Failed),
    Ok(DiscoverResponse_Ok),
}
impl sdk__::typed::Encode for DiscoverResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for DiscoverResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DiscoverResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<DiscoverResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<DiscoverResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DiscoverResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for DiscoverResponse { fn schema() -> &'static sdk__::schema::Node { &S__DiscoverResponse } }
pub static S__DiscoverResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__8, &P__12);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for DiscoverResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for DiscoverResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for DiscoverResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for DiscoverResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__DiscoverResponse_Failed } }
static S__DiscoverResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__14);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoverResponse_Ok {
    pub candidates: ::std::vec::Vec<Candidate>,
    pub joined: bool,
    pub lookup_error: ::core::option::Option<sdk__::typed::BoundedText<1, 1024>>,
    pub peers: u32,
    pub service_id: sdk__::typed::BoundedText<1, 256>,
}
impl sdk__::typed::Encode for DiscoverResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 5usize + usize::from(self.lookup_error.is_some())); sdk__::cbor::write_text(s__, "peers"); sdk__::cbor::write_uint(s__, u64::from(*(&self.peers))); sdk__::cbor::write_text(s__, "joined"); sdk__::cbor::write_bool(s__, *(&self.joined)); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "candidates"); { let l1__ = &self.candidates; sdk__::cbor::write_array_head(s__, l1__.len()); for x1__ in l1__.iter() { sdk__::typed::Encode::encode(x1__, s__); } } sdk__::cbor::write_text(s__, "service_id"); sdk__::cbor::write_text(s__, (&self.service_id).as_str()); if let ::core::option::Option::Some(x1__) = &self.lookup_error { sdk__::cbor::write_text(s__, "lookup_error"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for DiscoverResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { candidates: { let xs1__ = (v__.get("candidates")?).as_array()?; let mut o1__: ::std::vec::Vec<Candidate> = ::std::vec::Vec::with_capacity(xs1__.len()); for x1__ in xs1__ { o1__.push(<Candidate as sdk__::typed::FromValid>::from_valid(x1__)?); } o1__ }, joined: (v__.get("joined")?).as_bool()?, lookup_error: match v__.get("lookup_error") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 1024>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, peers: <u32>::try_from((v__.get("peers")?).as_u64()?).ok()?, service_id: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("service_id")?).as_str()?).ok()?, }) } }
impl sdk__::wipe::Wipe for DiscoverResponse_Ok { fn wipe(&mut self) { { let l1__ = &mut self.candidates; for x1__ in l1__.iter_mut() { sdk__::wipe::Wipe::wipe(x1__); } sdk__::typed::wipe_storage(l1__); } sdk__::wipe::Wipe::wipe(&mut self.joined); if let ::core::option::Option::Some(x1__) = &mut self.lookup_error { sdk__::wipe::Wipe::wipe(x1__); } self.lookup_error = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.peers); sdk__::wipe::Wipe::wipe(&mut self.service_id); } }
impl sdk__::typed::Typed for DiscoverResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__DiscoverResponse_Ok } }
static S__DiscoverResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__19);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiscoveryStatus {
    NotJoined,
    Unavailable,
    NoneAdvertising,
}
impl sdk__::typed::Encode for DiscoveryStatus { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::NotJoined => { sdk__::cbor::write_text(s__, "not_joined"); } Self::Unavailable => { sdk__::cbor::write_text(s__, "unavailable"); } Self::NoneAdvertising => { sdk__::cbor::write_text(s__, "none_advertising"); } } } }
impl sdk__::typed::FromValid for DiscoveryStatus { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__DiscoveryStatus, v__)? { 0 => ::core::option::Option::Some(Self::NotJoined), 1 => ::core::option::Option::Some(Self::Unavailable), 2 => ::core::option::Option::Some(Self::NoneAdvertising), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for DiscoveryStatus { fn wipe(&mut self) { match self { Self::NotJoined => {} Self::Unavailable => {} Self::NoneAdvertising => {} }} }
impl sdk__::typed::Typed for DiscoveryStatus { fn schema() -> &'static sdk__::schema::Node { &S__DiscoveryStatus } }
pub static S__DiscoveryStatus: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__23, &P__28);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub allocator_peer_id: ::core::option::Option<sdk__::typed::BoundedText<1, 128>>,
    pub discovered: ::core::option::Option<bool>,
    pub discovery: ::core::option::Option<DiscoveryStatus>,
    pub error: sdk__::typed::BoundedText<1, 1024>,
    pub kind: FailureKind,
    pub reason: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
    pub unconfirmed: ::core::option::Option<bool>,
}
impl sdk__::typed::Encode for Failure { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize + usize::from(self.allocator_peer_id.is_some()) + usize::from(self.discovered.is_some()) + usize::from(self.discovery.is_some()) + usize::from(self.reason.is_some()) + usize::from(self.unconfirmed.is_some())); sdk__::cbor::write_text(s__, "kind"); sdk__::typed::Encode::encode(&self.kind, s__); sdk__::cbor::write_text(s__, "error"); sdk__::cbor::write_text(s__, (&self.error).as_str()); if let ::core::option::Option::Some(x1__) = &self.reason { sdk__::cbor::write_text(s__, "reason"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.discovery { sdk__::cbor::write_text(s__, "discovery"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.discovered { sdk__::cbor::write_text(s__, "discovered"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.unconfirmed { sdk__::cbor::write_text(s__, "unconfirmed"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.allocator_peer_id { sdk__::cbor::write_text(s__, "allocator_peer_id"); sdk__::cbor::write_text(s__, (x1__).as_str()); }  } }
impl sdk__::typed::FromValid for Failure { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { allocator_peer_id: match v__.get("allocator_peer_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, discovered: match v__.get("discovered") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, discovery: match v__.get("discovery") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<DiscoveryStatus as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, error: <sdk__::typed::BoundedText<1, 1024>>::new((v__.get("error")?).as_str()?).ok()?, kind: <FailureKind as sdk__::typed::FromValid>::from_valid(v__.get("kind")?)?, reason: match v__.get("reason") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, unconfirmed: match v__.get("unconfirmed") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Failure { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.allocator_peer_id { sdk__::wipe::Wipe::wipe(x1__); } self.allocator_peer_id = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.discovered { sdk__::wipe::Wipe::wipe(x1__); } self.discovered = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.discovery { sdk__::wipe::Wipe::wipe(x1__); } self.discovery = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.error); sdk__::wipe::Wipe::wipe(&mut self.kind); if let ::core::option::Option::Some(x1__) = &mut self.reason { sdk__::wipe::Wipe::wipe(x1__); } self.reason = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.unconfirmed { sdk__::wipe::Wipe::wipe(x1__); } self.unconfirmed = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Failure { fn schema() -> &'static sdk__::schema::Node { &S__Failure } }
pub static S__Failure: sdk__::schema::Node = sdk__::schema::Node::Map(&F__32);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FailureKind {
    Failed,
    Refused,
    AuthFailed,
    NoProvider,
    Unconfirmed,
    NotSubmitted,
    InvalidRequest,
}
impl sdk__::typed::Encode for FailureKind { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed => { sdk__::cbor::write_text(s__, "failed"); } Self::Refused => { sdk__::cbor::write_text(s__, "refused"); } Self::AuthFailed => { sdk__::cbor::write_text(s__, "auth_failed"); } Self::NoProvider => { sdk__::cbor::write_text(s__, "no_provider"); } Self::Unconfirmed => { sdk__::cbor::write_text(s__, "unconfirmed"); } Self::NotSubmitted => { sdk__::cbor::write_text(s__, "not_submitted"); } Self::InvalidRequest => { sdk__::cbor::write_text(s__, "invalid_request"); } } } }
impl sdk__::typed::FromValid for FailureKind { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__FailureKind, v__)? { 0 => ::core::option::Option::Some(Self::Failed), 1 => ::core::option::Option::Some(Self::Refused), 2 => ::core::option::Option::Some(Self::AuthFailed), 3 => ::core::option::Option::Some(Self::NoProvider), 4 => ::core::option::Option::Some(Self::Unconfirmed), 5 => ::core::option::Option::Some(Self::NotSubmitted), 6 => ::core::option::Option::Some(Self::InvalidRequest), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for FailureKind { fn wipe(&mut self) { match self { Self::Failed => {} Self::Refused => {} Self::AuthFailed => {} Self::NoProvider => {} Self::Unconfirmed => {} Self::NotSubmitted => {} Self::InvalidRequest => {} }} }
impl sdk__::typed::Typed for FailureKind { fn schema() -> &'static sdk__::schema::Node { &S__FailureKind } }
pub static S__FailureKind: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__40, &P__49);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multiaddr(pub sdk__::typed::BoundedText<1, 256>);
impl sdk__::typed::Encode for Multiaddr { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for Multiaddr { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 256>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for Multiaddr { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for Multiaddr { fn schema() -> &'static sdk__::schema::Node { &S__Multiaddr } }
pub static S__Multiaddr: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdRequest {
}
impl sdk__::typed::Encode for PeerIdRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize);  } }
impl sdk__::typed::FromValid for PeerIdRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { }) } }
impl sdk__::wipe::Wipe for PeerIdRequest { fn wipe(&mut self) { } }
impl sdk__::typed::Typed for PeerIdRequest { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdRequest } }
pub static S__PeerIdRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__50);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PeerIdResponse {
    Failed(PeerIdResponse_Failed),
    Ok(PeerIdResponse_Ok),
}
impl sdk__::typed::Encode for PeerIdResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Ok(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for PeerIdResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__PeerIdResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<PeerIdResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Ok(<PeerIdResponse_Ok as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for PeerIdResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Ok(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for PeerIdResponse { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse } }
pub static S__PeerIdResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__51, &P__55);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for PeerIdResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for PeerIdResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for PeerIdResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for PeerIdResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse_Failed } }
static S__PeerIdResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__57);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdResponse_Ok {
    pub peer_id: PeerIdStr,
}
impl sdk__::typed::Encode for PeerIdResponse_Ok { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "ok"); sdk__::cbor::write_text(s__, "peer_id"); sdk__::typed::Encode::encode(&self.peer_id, s__);  } }
impl sdk__::typed::FromValid for PeerIdResponse_Ok { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { peer_id: <PeerIdStr as sdk__::typed::FromValid>::from_valid(v__.get("peer_id")?)?, }) } }
impl sdk__::wipe::Wipe for PeerIdResponse_Ok { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.peer_id); } }
impl sdk__::typed::Typed for PeerIdResponse_Ok { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdResponse_Ok } }
static S__PeerIdResponse_Ok: sdk__::schema::Node = sdk__::schema::Node::Map(&F__59);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PeerIdStr(pub sdk__::typed::BoundedText<1, 128>);
impl sdk__::typed::Encode for PeerIdStr { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_text(s__, (&self.0).as_str()); } }
impl sdk__::typed::FromValid for PeerIdStr { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self(<sdk__::typed::BoundedText<1, 128>>::new((v__).as_str()?).ok()?)) } }
impl sdk__::wipe::Wipe for PeerIdStr { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.0);} }
impl sdk__::typed::Typed for PeerIdStr { fn schema() -> &'static sdk__::schema::Node { &S__PeerIdStr } }
pub static S__PeerIdStr: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestRequest {
    pub allocator_multiaddr: ::core::option::Option<sdk__::typed::BoundedText<0, 256>>,
    pub allocator_peer_id: ::core::option::Option<sdk__::typed::BoundedText<0, 128>>,
    pub auth_args_json: ::core::option::Option<sdk__::typed::BoundedText<0, 16384>>,
    pub auth_payload: ::core::option::Option<sdk__::typed::BoundedBytes<0, 4096>>,
    pub auth_provider: ::core::option::Option<sdk__::typed::BoundedText<0, 128>>,
    pub auth_type: ::core::option::Option<sdk__::typed::BoundedText<0, 128>>,
    pub bootstrap_peers: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<0, 256>>>,
    pub config: ::core::option::Option<sdk__::typed::BoundedText<0, 256>>,
    pub discover: ::core::option::Option<bool>,
    pub identity_commitment: [u8; 32],
    pub rate: ::core::option::Option<u64>,
}
impl sdk__::typed::Encode for RequestRequest { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 1usize + usize::from(self.allocator_multiaddr.is_some()) + usize::from(self.allocator_peer_id.is_some()) + usize::from(self.auth_args_json.is_some()) + usize::from(self.auth_payload.is_some()) + usize::from(self.auth_provider.is_some()) + usize::from(self.auth_type.is_some()) + usize::from(self.bootstrap_peers.is_some()) + usize::from(self.config.is_some()) + usize::from(self.discover.is_some()) + usize::from(self.rate.is_some())); if let ::core::option::Option::Some(x1__) = &self.rate { sdk__::cbor::write_text(s__, "rate"); sdk__::cbor::write_uint(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.config { sdk__::cbor::write_text(s__, "config"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.discover { sdk__::cbor::write_text(s__, "discover"); sdk__::cbor::write_bool(s__, *(x1__)); } if let ::core::option::Option::Some(x1__) = &self.auth_type { sdk__::cbor::write_text(s__, "auth_type"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.auth_payload { sdk__::cbor::write_text(s__, "auth_payload"); sdk__::cbor::write_bytes(s__, (x1__).as_bytes()); } if let ::core::option::Option::Some(x1__) = &self.auth_provider { sdk__::cbor::write_text(s__, "auth_provider"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.auth_args_json { sdk__::cbor::write_text(s__, "auth_args_json"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.bootstrap_peers { sdk__::cbor::write_text(s__, "bootstrap_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } } if let ::core::option::Option::Some(x1__) = &self.allocator_peer_id { sdk__::cbor::write_text(s__, "allocator_peer_id"); sdk__::cbor::write_text(s__, (x1__).as_str()); } if let ::core::option::Option::Some(x1__) = &self.allocator_multiaddr { sdk__::cbor::write_text(s__, "allocator_multiaddr"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "identity_commitment"); sdk__::cbor::write_bytes(s__, &self.identity_commitment);  } }
impl sdk__::typed::FromValid for RequestRequest { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { allocator_multiaddr: match v__.get("allocator_multiaddr") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, allocator_peer_id: match v__.get("allocator_peer_id") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, auth_args_json: match v__.get("auth_args_json") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 16384>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, auth_payload: match v__.get("auth_payload") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedBytes<0, 4096>>::new((x1__).as_bytes()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, auth_provider: match v__.get("auth_provider") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, auth_type: match v__.get("auth_type") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 128>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, bootstrap_peers: match v__.get("bootstrap_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<0, 256>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<0, 256>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, config: match v__.get("config") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<0, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, discover: match v__.get("discover") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_bool()?), ::core::option::Option::None => ::core::option::Option::None }, identity_commitment: <[u8; 32]>::try_from((v__.get("identity_commitment")?).as_bytes()?).ok()?, rate: match v__.get("rate") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some((x1__).as_u64()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RequestRequest { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.allocator_multiaddr { sdk__::wipe::Wipe::wipe(x1__); } self.allocator_multiaddr = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.allocator_peer_id { sdk__::wipe::Wipe::wipe(x1__); } self.allocator_peer_id = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.auth_args_json { sdk__::wipe::Wipe::wipe(x1__); } self.auth_args_json = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.auth_payload { sdk__::wipe::Wipe::wipe(x1__); } self.auth_payload = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.auth_provider { sdk__::wipe::Wipe::wipe(x1__); } self.auth_provider = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.auth_type { sdk__::wipe::Wipe::wipe(x1__); } self.auth_type = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.bootstrap_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.bootstrap_peers = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.config { sdk__::wipe::Wipe::wipe(x1__); } self.config = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.discover { sdk__::wipe::Wipe::wipe(x1__); } self.discover = ::core::option::Option::None; sdk__::wipe::Wipe::wipe(&mut self.identity_commitment); if let ::core::option::Option::Some(x1__) = &mut self.rate { sdk__::wipe::Wipe::wipe(x1__); } self.rate = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RequestRequest { fn schema() -> &'static sdk__::schema::Node { &S__RequestRequest } }
pub static S__RequestRequest: sdk__::schema::Node = sdk__::schema::Node::Map(&F__70);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RequestResponse {
    Failed(RequestResponse_Failed),
    Granted(RequestResponse_Granted),
}
impl sdk__::typed::Encode for RequestResponse { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Failed(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } Self::Granted(x1__) => { sdk__::typed::Encode::encode(x1__, s__); } } } }
impl sdk__::typed::FromValid for RequestResponse { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__RequestResponse, v__)? { 0 => ::core::option::Option::Some(Self::Failed(<RequestResponse_Failed as sdk__::typed::FromValid>::from_valid(v__)?)), 1 => ::core::option::Option::Some(Self::Granted(<RequestResponse_Granted as sdk__::typed::FromValid>::from_valid(v__)?)), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for RequestResponse { fn wipe(&mut self) { match self { Self::Failed(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } Self::Granted(x1__) => { sdk__::wipe::Wipe::wipe(x1__); } }} }
impl sdk__::typed::Typed for RequestResponse { fn schema() -> &'static sdk__::schema::Node { &S__RequestResponse } }
pub static S__RequestResponse: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__71, &P__75);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestResponse_Failed {
    pub failure: Failure,
}
impl sdk__::typed::Encode for RequestResponse_Failed { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 2usize); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "failed"); sdk__::cbor::write_text(s__, "failure"); sdk__::typed::Encode::encode(&self.failure, s__);  } }
impl sdk__::typed::FromValid for RequestResponse_Failed { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { failure: <Failure as sdk__::typed::FromValid>::from_valid(v__.get("failure")?)?, }) } }
impl sdk__::wipe::Wipe for RequestResponse_Failed { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.failure); } }
impl sdk__::typed::Typed for RequestResponse_Failed { fn schema() -> &'static sdk__::schema::Node { &S__RequestResponse_Failed } }
static S__RequestResponse_Failed: sdk__::schema::Node = sdk__::schema::Node::Map(&F__77);
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestResponse_Granted {
    pub allocator_peer_id: PeerIdStr,
    pub config_account: sdk__::typed::BoundedText<1, 256>,
    pub discovered: bool,
    pub id_commitment: [u8; 32],
    pub leaf_index: u64,
    pub tx_hash: ::core::option::Option<sdk__::typed::BoundedText<1, 256>>,
}
impl sdk__::typed::Encode for RequestResponse_Granted { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 6usize + usize::from(self.tx_hash.is_some())); sdk__::cbor::write_text(s__, "status"); sdk__::cbor::write_text(s__, "granted"); if let ::core::option::Option::Some(x1__) = &self.tx_hash { sdk__::cbor::write_text(s__, "tx_hash"); sdk__::cbor::write_text(s__, (x1__).as_str()); } sdk__::cbor::write_text(s__, "discovered"); sdk__::cbor::write_bool(s__, *(&self.discovered)); sdk__::cbor::write_text(s__, "leaf_index"); sdk__::cbor::write_uint(s__, *(&self.leaf_index)); sdk__::cbor::write_text(s__, "id_commitment"); sdk__::cbor::write_bytes(s__, &self.id_commitment); sdk__::cbor::write_text(s__, "config_account"); sdk__::cbor::write_text(s__, (&self.config_account).as_str()); sdk__::cbor::write_text(s__, "allocator_peer_id"); sdk__::typed::Encode::encode(&self.allocator_peer_id, s__);  } }
impl sdk__::typed::FromValid for RequestResponse_Granted { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { allocator_peer_id: <PeerIdStr as sdk__::typed::FromValid>::from_valid(v__.get("allocator_peer_id")?)?, config_account: <sdk__::typed::BoundedText<1, 256>>::new((v__.get("config_account")?).as_str()?).ok()?, discovered: (v__.get("discovered")?).as_bool()?, id_commitment: <[u8; 32]>::try_from((v__.get("id_commitment")?).as_bytes()?).ok()?, leaf_index: (v__.get("leaf_index")?).as_u64()?, tx_hash: match v__.get("tx_hash") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<sdk__::typed::BoundedText<1, 256>>::new((x1__).as_str()?).ok()?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for RequestResponse_Granted { fn wipe(&mut self) { sdk__::wipe::Wipe::wipe(&mut self.allocator_peer_id); sdk__::wipe::Wipe::wipe(&mut self.config_account); sdk__::wipe::Wipe::wipe(&mut self.discovered); sdk__::wipe::Wipe::wipe(&mut self.id_commitment); sdk__::wipe::Wipe::wipe(&mut self.leaf_index); if let ::core::option::Option::Some(x1__) = &mut self.tx_hash { sdk__::wipe::Wipe::wipe(x1__); } self.tx_hash = ::core::option::Option::None; } }
impl sdk__::typed::Typed for RequestResponse_Granted { fn schema() -> &'static sdk__::schema::Node { &S__RequestResponse_Granted } }
static S__RequestResponse_Granted: sdk__::schema::Node = sdk__::schema::Node::Map(&F__82);
static N__1: sdk__::schema::Node = sdk__::schema::Node::List(&S__Multiaddr);
static F__2: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "addrs", optional: false, node: &N__1 }, sdk__::schema::Field { name: "peer_id", optional: false, node: &S__PeerIdStr }];
static N__3: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static N__4: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__5: sdk__::schema::Node = sdk__::schema::Node::List(&N__4);
static N__6: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static F__7: [sdk__::schema::Field; 3] = [sdk__::schema::Field { name: "auth_type", optional: true, node: &N__3 }, sdk__::schema::Field { name: "bootstrap_peers", optional: true, node: &N__5 }, sdk__::schema::Field { name: "config", optional: false, node: &N__6 }];
static I__8: [&sdk__::schema::Node; 2] = [&S__DiscoverResponse_Failed, &S__DiscoverResponse_Ok];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__11: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "candidates", &B__11);
static N__13: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__14: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__13 }];
static N__15: sdk__::schema::Node = sdk__::schema::Node::List(&S__Candidate);
static N__16: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static N__17: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__18: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__19: [sdk__::schema::Field; 6] = [sdk__::schema::Field { name: "candidates", optional: false, node: &N__15 }, sdk__::schema::Field { name: "joined", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "lookup_error", optional: true, node: &N__16 }, sdk__::schema::Field { name: "peers", optional: false, node: &sdk__::schema::UINT32 }, sdk__::schema::Field { name: "service_id", optional: false, node: &N__17 }, sdk__::schema::Field { name: "status", optional: false, node: &N__18 }];
static N__20: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not_joined"));
static N__21: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unavailable"));
static N__22: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("none_advertising"));
static I__23: [&sdk__::schema::Node; 3] = [&N__20, &N__21, &N__22];
static P__24: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__25: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__26: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static B__27: [sdk__::schema::Branch; 5] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not_joined")), next: ::core::option::Option::Some(&P__24) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unavailable")), next: ::core::option::Option::Some(&P__25) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("none_advertising")), next: ::core::option::Option::Some(&P__26) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__28: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__27);
static N__29: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 128 });
static N__30: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 1024 });
static N__31: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__32: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "allocator_peer_id", optional: true, node: &N__29 }, sdk__::schema::Field { name: "discovered", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "discovery", optional: true, node: &S__DiscoveryStatus }, sdk__::schema::Field { name: "error", optional: false, node: &N__30 }, sdk__::schema::Field { name: "kind", optional: false, node: &S__FailureKind }, sdk__::schema::Field { name: "reason", optional: true, node: &N__31 }, sdk__::schema::Field { name: "unconfirmed", optional: true, node: &sdk__::schema::BOOL }];
static N__33: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static N__34: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("refused"));
static N__35: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("auth_failed"));
static N__36: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("no_provider"));
static N__37: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("unconfirmed"));
static N__38: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("not_submitted"));
static N__39: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("invalid_request"));
static I__40: [&sdk__::schema::Node; 7] = [&N__33, &N__34, &N__35, &N__36, &N__37, &N__38, &N__39];
static P__41: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__42: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__43: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__44: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static P__45: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(4);
static P__46: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(5);
static P__47: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(6);
static B__48: [sdk__::schema::Branch; 9] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("failed")), next: ::core::option::Option::Some(&P__41) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("refused")), next: ::core::option::Option::Some(&P__42) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("auth_failed")), next: ::core::option::Option::Some(&P__43) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("no_provider")), next: ::core::option::Option::Some(&P__44) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("unconfirmed")), next: ::core::option::Option::Some(&P__45) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("not_submitted")), next: ::core::option::Option::Some(&P__46) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("invalid_request")), next: ::core::option::Option::Some(&P__47) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__49: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__48);
static F__50: [sdk__::schema::Field; 0] = [];
static I__51: [&sdk__::schema::Node; 2] = [&S__PeerIdResponse_Failed, &S__PeerIdResponse_Ok];
static P__52: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__53: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static B__54: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__52) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__53) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__55: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "failure", &B__54);
static N__56: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__57: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__56 }];
static N__58: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("ok"));
static F__59: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "peer_id", optional: false, node: &S__PeerIdStr }, sdk__::schema::Field { name: "status", optional: false, node: &N__58 }];
static N__60: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__61: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static N__62: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 16384 });
static N__63: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 0, max: 4096 });
static N__64: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static N__65: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 128 });
static N__66: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__67: sdk__::schema::Node = sdk__::schema::Node::List(&N__66);
static N__68: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 0, max: 256 });
static N__69: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static F__70: [sdk__::schema::Field; 11] = [sdk__::schema::Field { name: "allocator_multiaddr", optional: true, node: &N__60 }, sdk__::schema::Field { name: "allocator_peer_id", optional: true, node: &N__61 }, sdk__::schema::Field { name: "auth_args_json", optional: true, node: &N__62 }, sdk__::schema::Field { name: "auth_payload", optional: true, node: &N__63 }, sdk__::schema::Field { name: "auth_provider", optional: true, node: &N__64 }, sdk__::schema::Field { name: "auth_type", optional: true, node: &N__65 }, sdk__::schema::Field { name: "bootstrap_peers", optional: true, node: &N__67 }, sdk__::schema::Field { name: "config", optional: true, node: &N__68 }, sdk__::schema::Field { name: "discover", optional: true, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "identity_commitment", optional: false, node: &N__69 }, sdk__::schema::Field { name: "rate", optional: true, node: &sdk__::schema::UINT64 }];
static I__71: [&sdk__::schema::Node; 2] = [&S__RequestResponse_Failed, &S__RequestResponse_Granted];
static P__72: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__73: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static B__74: [sdk__::schema::Branch; 3] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Absent, next: ::core::option::Option::Some(&P__72) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::Some(&P__73) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__75: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::FieldLiteral, "allocator_peer_id", &B__74);
static N__76: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("failed"));
static F__77: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "failure", optional: false, node: &S__Failure }, sdk__::schema::Field { name: "status", optional: false, node: &N__76 }];
static N__78: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__79: sdk__::schema::Node = sdk__::schema::Node::Bytes(sdk__::schema::Size { min: 32, max: 32 });
static N__80: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("granted"));
static N__81: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static F__82: [sdk__::schema::Field; 7] = [sdk__::schema::Field { name: "allocator_peer_id", optional: false, node: &S__PeerIdStr }, sdk__::schema::Field { name: "config_account", optional: false, node: &N__78 }, sdk__::schema::Field { name: "discovered", optional: false, node: &sdk__::schema::BOOL }, sdk__::schema::Field { name: "id_commitment", optional: false, node: &N__79 }, sdk__::schema::Field { name: "leaf_index", optional: false, node: &sdk__::schema::UINT64 }, sdk__::schema::Field { name: "status", optional: false, node: &N__80 }, sdk__::schema::Field { name: "tx_hash", optional: true, node: &N__81 }];
}
/// The module's configuration types and commitment roots (CONFIG §2, §6).
#[rustfmt::skip]
pub mod configuration {
pub static ROOTS: ::logos_sdk::provider::ConfigurationRoots = ::logos_sdk::provider::ConfigurationRoots { schema_root: [0x96, 0x57, 0x2e, 0xd1, 0x74, 0xba, 0x7a, 0xfd, 0x81, 0xc0, 0x62, 0xc1, 0xca, 0xc1, 0x88, 0xb0, 0x7a, 0x86, 0x2d, 0x57, 0xb6, 0x31, 0xd4, 0xde, 0xd3, 0x6f, 0x32, 0x80, 0xfa, 0x2a, 0x9f, 0x06], subtree_root: [0xb8, 0xdd, 0x07, 0xbf, 0x28, 0x82, 0x11, 0xa2, 0x4c, 0xe7, 0x82, 0xfe, 0xce, 0x97, 0x07, 0xba, 0xfe, 0x57, 0x8c, 0xff, 0x65, 0x12, 0xf3, 0x2a, 0x48, 0x79, 0x43, 0xaa, 0x64, 0xb0, 0x8b, 0x35] };
#[rustfmt::skip]
pub mod membership_alloc {
use ::logos_sdk as sdk__;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    pub default_bootstrap_peers: ::core::option::Option<::std::vec::Vec<sdk__::typed::BoundedText<1, 256>>>,
    pub log_level: ::core::option::Option<Configuration_LogLevel>,
}
impl sdk__::typed::Encode for Configuration { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { sdk__::cbor::write_map_head(s__, 0usize + usize::from(self.default_bootstrap_peers.is_some()) + usize::from(self.log_level.is_some())); if let ::core::option::Option::Some(x1__) = &self.log_level { sdk__::cbor::write_text(s__, "log_level"); sdk__::typed::Encode::encode(x1__, s__); } if let ::core::option::Option::Some(x1__) = &self.default_bootstrap_peers { sdk__::cbor::write_text(s__, "default_bootstrap_peers"); { let l2__ = x1__; sdk__::cbor::write_array_head(s__, l2__.len()); for x2__ in l2__.iter() { sdk__::cbor::write_text(s__, (x2__).as_str()); } } }  } }
impl sdk__::typed::FromValid for Configuration { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { ::core::option::Option::Some(Self { default_bootstrap_peers: match v__.get("default_bootstrap_peers") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some({ let xs2__ = (x1__).as_array()?; let mut o2__: ::std::vec::Vec<sdk__::typed::BoundedText<1, 256>> = ::std::vec::Vec::with_capacity(xs2__.len()); for x2__ in xs2__ { o2__.push(<sdk__::typed::BoundedText<1, 256>>::new((x2__).as_str()?).ok()?); } o2__ }), ::core::option::Option::None => ::core::option::Option::None }, log_level: match v__.get("log_level") { ::core::option::Option::Some(x1__) => ::core::option::Option::Some(<Configuration_LogLevel as sdk__::typed::FromValid>::from_valid(x1__)?), ::core::option::Option::None => ::core::option::Option::None }, }) } }
impl sdk__::wipe::Wipe for Configuration { fn wipe(&mut self) { if let ::core::option::Option::Some(x1__) = &mut self.default_bootstrap_peers { { let l2__ = x1__; for x2__ in l2__.iter_mut() { sdk__::wipe::Wipe::wipe(x2__); } sdk__::typed::wipe_storage(l2__); } } self.default_bootstrap_peers = ::core::option::Option::None; if let ::core::option::Option::Some(x1__) = &mut self.log_level { sdk__::wipe::Wipe::wipe(x1__); } self.log_level = ::core::option::Option::None; } }
impl sdk__::typed::Typed for Configuration { fn schema() -> &'static sdk__::schema::Node { &S__Configuration } }
pub static S__Configuration: sdk__::schema::Node = sdk__::schema::Node::Map(&F__3);
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Configuration_LogLevel {
    Arm0,
    Arm1,
    Arm2,
    Arm3,
}
impl sdk__::typed::Encode for Configuration_LogLevel { fn encode(&self, s__: &mut dyn sdk__::cbor::Sink) { match self { Self::Arm0 => { sdk__::cbor::write_text(s__, "info"); } Self::Arm1 => { sdk__::cbor::write_text(s__, "warn"); } Self::Arm2 => { sdk__::cbor::write_text(s__, "debug"); } Self::Arm3 => { sdk__::cbor::write_text(s__, "error"); } } } }
impl sdk__::typed::FromValid for Configuration_LogLevel { fn from_valid(v__: &sdk__::cbor::Value) -> ::core::option::Option<Self> { match sdk__::schema::select_arm(&S__Configuration_LogLevel, v__)? { 0 => ::core::option::Option::Some(Self::Arm0), 1 => ::core::option::Option::Some(Self::Arm1), 2 => ::core::option::Option::Some(Self::Arm2), 3 => ::core::option::Option::Some(Self::Arm3), _ => ::core::option::Option::None } } }
impl sdk__::wipe::Wipe for Configuration_LogLevel { fn wipe(&mut self) { match self { Self::Arm0 => {} Self::Arm1 => {} Self::Arm2 => {} Self::Arm3 => {} }} }
impl sdk__::typed::Typed for Configuration_LogLevel { fn schema() -> &'static sdk__::schema::Node { &S__Configuration_LogLevel } }
static S__Configuration_LogLevel: sdk__::schema::Node = sdk__::schema::Node::Choice(&I__8, &P__14);
static N__1: sdk__::schema::Node = sdk__::schema::Node::Text(sdk__::schema::Size { min: 1, max: 256 });
static N__2: sdk__::schema::Node = sdk__::schema::Node::List(&N__1);
static F__3: [sdk__::schema::Field; 2] = [sdk__::schema::Field { name: "default_bootstrap_peers", optional: true, node: &N__2 }, sdk__::schema::Field { name: "log_level", optional: true, node: &S__Configuration_LogLevel }];
static N__4: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("info"));
static N__5: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("warn"));
static N__6: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("debug"));
static N__7: sdk__::schema::Node = sdk__::schema::Node::Literal(sdk__::schema::Literal::Text("error"));
static I__8: [&sdk__::schema::Node; 4] = [&N__4, &N__5, &N__6, &N__7];
static P__9: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(0);
static P__10: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(1);
static P__11: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(2);
static P__12: sdk__::schema::Plan = sdk__::schema::Plan::Leaf(3);
static B__13: [sdk__::schema::Branch; 6] = [sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("info")), next: ::core::option::Option::Some(&P__9) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("warn")), next: ::core::option::Option::Some(&P__10) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("debug")), next: ::core::option::Option::Some(&P__11) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Literal(sdk__::schema::Literal::Text("error")), next: ::core::option::Option::Some(&P__12) }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::Other, next: ::core::option::Option::None }, sdk__::schema::Branch { outcome: sdk__::schema::Outcome::NotApplicable, next: ::core::option::Option::None }];
static P__14: sdk__::schema::Plan = sdk__::schema::Plan::Test(sdk__::schema::Test::ScalarLiteral, "", &B__13);
}
}
/// The C mirror of membership_allocation_client_module_types.h: its declarations, laid out as the C compiler lays them out.
#[rustfmt::skip]
pub mod C {
use ::logos_sdk as sdk__;
pub type logos_bstr_size_0_4096_t = *const u8;
pub type logos_tstr_size_0_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_16384_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_0_256_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_1024_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_128_t = *const ::std::ffi::c_char;
pub type logos_tstr_size_1_256_t = *const ::std::ffi::c_char;
pub type logos_membership_alloc_Discovery_status_KIND_t = u32;
pub const LOGOS_ARM_membership_alloc_Discovery_status_CASE_None_advertising: logos_membership_alloc_Discovery_status_KIND_t = 0;
pub const LOGOS_ARM_membership_alloc_Discovery_status_CASE_Not_joined: logos_membership_alloc_Discovery_status_KIND_t = 1;
pub const LOGOS_ARM_membership_alloc_Discovery_status_CASE_Unavailable: logos_membership_alloc_Discovery_status_KIND_t = 2;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Discovery_status_t {
    pub kind: logos_membership_alloc_Discovery_status_KIND_t,
}
pub type logos_membership_alloc_Failure_kind_KIND_t = u32;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Auth_failed: logos_membership_alloc_Failure_kind_KIND_t = 0;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Failed: logos_membership_alloc_Failure_kind_KIND_t = 1;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Invalid_request: logos_membership_alloc_Failure_kind_KIND_t = 2;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_No_provider: logos_membership_alloc_Failure_kind_KIND_t = 3;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Not_submitted: logos_membership_alloc_Failure_kind_KIND_t = 4;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Refused: logos_membership_alloc_Failure_kind_KIND_t = 5;
pub const LOGOS_ARM_membership_alloc_Failure_kind_CASE_Unconfirmed: logos_membership_alloc_Failure_kind_KIND_t = 6;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Failure_kind_t {
    pub kind: logos_membership_alloc_Failure_kind_KIND_t,
}
pub type logos_membership_alloc_Multiaddr_t = logos_tstr_size_1_256_t;
pub type logos_membership_alloc_Peer_id_str_t = logos_tstr_size_1_128_t;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Candidate_t {
    pub addrs: *const logos_membership_alloc_Multiaddr_t,
    pub addrs_count: usize,
    pub peer_id: logos_membership_alloc_Peer_id_str_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Failure_t {
    pub has_allocator_peer_id: bool,
    pub allocator_peer_id: logos_tstr_size_1_128_t,
    pub has_discovered: bool,
    pub discovered: bool,
    pub has_discovery: bool,
    pub discovery: logos_membership_alloc_Discovery_status_t,
    pub error: logos_tstr_size_1_1024_t,
    pub kind: logos_membership_alloc_Failure_kind_t,
    pub has_reason: bool,
    pub reason: logos_tstr_size_1_256_t,
    pub has_unconfirmed: bool,
    pub unconfirmed: bool,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Peer_id_response_AR_Ok_t {
    pub peer_id: logos_membership_alloc_Peer_id_str_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Request_response_AR_Granted_t {
    pub allocator_peer_id: logos_membership_alloc_Peer_id_str_t,
    pub config_account: logos_tstr_size_1_256_t,
    pub discovered: bool,
    pub id_commitment: [u8; 32],
    pub leaf_index: u64,
    pub status: *const ::std::ffi::c_char,
    pub has_tx_hash: bool,
    pub tx_hash: logos_tstr_size_1_256_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Discover_response_AR_Failed_t {
    pub failure: logos_membership_alloc_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Discover_response_AR_Ok_t {
    pub candidates: *const logos_membership_alloc_Candidate_t,
    pub candidates_count: usize,
    pub joined: bool,
    pub has_lookup_error: bool,
    pub lookup_error: logos_tstr_size_1_1024_t,
    pub peers: u32,
    pub service_id: logos_tstr_size_1_256_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Peer_id_response_AR_Failed_t {
    pub failure: logos_membership_alloc_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Request_response_AR_Failed_t {
    pub failure: logos_membership_alloc_Failure_t,
    pub status: *const ::std::ffi::c_char,
}
pub type logos_membership_alloc_Discover_response_KIND_t = u32;
pub const LOGOS_ARM_membership_alloc_Discover_response_CASE_Failed: logos_membership_alloc_Discover_response_KIND_t = 0;
pub const LOGOS_ARM_membership_alloc_Discover_response_CASE_Ok: logos_membership_alloc_Discover_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_alloc_Discover_response_t_value {
    pub arm_Failed: logos_membership_alloc_Discover_response_AR_Failed_t,
    pub arm_Ok: logos_membership_alloc_Discover_response_AR_Ok_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Discover_response_t {
    pub kind: logos_membership_alloc_Discover_response_KIND_t,
    pub value: logos_membership_alloc_Discover_response_t_value,
}
pub type logos_membership_alloc_Peer_id_response_KIND_t = u32;
pub const LOGOS_ARM_membership_alloc_Peer_id_response_CASE_Failed: logos_membership_alloc_Peer_id_response_KIND_t = 0;
pub const LOGOS_ARM_membership_alloc_Peer_id_response_CASE_Ok: logos_membership_alloc_Peer_id_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_alloc_Peer_id_response_t_value {
    pub arm_Failed: logos_membership_alloc_Peer_id_response_AR_Failed_t,
    pub arm_Ok: logos_membership_alloc_Peer_id_response_AR_Ok_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Peer_id_response_t {
    pub kind: logos_membership_alloc_Peer_id_response_KIND_t,
    pub value: logos_membership_alloc_Peer_id_response_t_value,
}
pub type logos_membership_alloc_Request_response_KIND_t = u32;
pub const LOGOS_ARM_membership_alloc_Request_response_CASE_Failed: logos_membership_alloc_Request_response_KIND_t = 0;
pub const LOGOS_ARM_membership_alloc_Request_response_CASE_Granted: logos_membership_alloc_Request_response_KIND_t = 1;
#[repr(C)]
#[derive(Clone, Copy)]
pub union logos_membership_alloc_Request_response_t_value {
    pub arm_Failed: logos_membership_alloc_Request_response_AR_Failed_t,
    pub arm_Granted: logos_membership_alloc_Request_response_AR_Granted_t,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct logos_membership_alloc_Request_response_t {
    pub kind: logos_membership_alloc_Request_response_KIND_t,
    pub value: logos_membership_alloc_Request_response_t_value,
}
pub type logos_membership_alloc_Discover_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_tstr_size_0_128_t, bool, *const logos_tstr_size_0_256_t, usize, logos_tstr_size_0_256_t, *mut logos_membership_alloc_Discover_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_membership_alloc_Peer_id_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, *mut logos_membership_alloc_Peer_id_response_t) -> sdk__::abi::c::logos_result_t;
pub type logos_membership_alloc_Request_FN_t = unsafe extern "C" fn(*mut sdk__::abi::c::logos_module_context_t, *mut sdk__::abi::c::logos_response_owner_t, bool, logos_tstr_size_0_256_t, bool, logos_tstr_size_0_128_t, bool, logos_tstr_size_0_16384_t, bool, logos_bstr_size_0_4096_t, usize, bool, logos_tstr_size_0_128_t, bool, logos_tstr_size_0_128_t, bool, *const logos_tstr_size_0_256_t, usize, bool, logos_tstr_size_0_256_t, bool, bool, *const [u8; 32], bool, u64, *mut logos_membership_alloc_Request_response_t) -> sdk__::abi::c::logos_result_t;
}
