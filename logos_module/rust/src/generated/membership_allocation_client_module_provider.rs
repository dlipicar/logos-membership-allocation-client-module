// membership_allocation_client_module_provider.rs: the shared-mode provider trait, C converters and runtime
// bridge of module membership_allocation_client_module, rendered by logos-sdk-gen from description format version 1.
// A sibling of membership_allocation_client_module_types. Do not edit.
#![allow(dead_code, missing_docs, missing_debug_implementations, missing_copy_implementations, non_camel_case_types, non_snake_case, non_upper_case_globals, unreachable_pub, unused_braces, unused_imports, unused_mut, unused_parens, unused_unsafe, unused_qualifications, unused_results, unused_variables, trivial_casts, trivial_numeric_casts, clippy::all, clippy::pedantic, clippy::nursery, clippy::restriction)]

use super::membership_allocation_client_module_types as t__;
use ::logos_sdk as sdk__;

/// The shared-mode provider trait for this module (INTERFACE §2.6, §2.8).
#[rustfmt::skip]
pub trait Provider: Send + Sync + 'static {
    /// Initializes a module instance with its checked configuration.
    fn init(init: sdk__::provider::ModuleInit, config: t__::configuration::membership_alloc::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure> where Self: Sized;
    /// Optional teardown hook run during `_MODULE_destroy`.
    fn destroy(self) where Self: Sized {}
    /// Handles `discover` (`membership_alloc.discover`).
    fn discover(&self, request: t__::membership_alloc::DiscoverRequest) -> ::core::result::Result<t__::membership_alloc::DiscoverResponse, sdk__::failure::Failure>;
    /// Handles `peer_id` (`membership_alloc.peer_id`).
    fn peer_id(&self, request: t__::membership_alloc::PeerIdRequest) -> ::core::result::Result<t__::membership_alloc::PeerIdResponse, sdk__::failure::Failure>;
    /// Handles `request` (`membership_alloc.request`).
    fn request(&self, request: t__::membership_alloc::RequestRequest) -> ::core::result::Result<t__::membership_alloc::RequestResponse, sdk__::failure::Failure>;
}

/// The confined-mode provider trait for this module (G335, INTERFACE §2.9.2).
/// The module type need not be `Send` or `Sync`: it is created, invoked, destroyed,
/// and dropped exclusively on its confined module thread.
#[rustfmt::skip]
pub trait ConfinedProvider: ::core::marker::Sized + 'static {
    /// Initializes a confined module instance on its module thread with its checked configuration.
    fn init(init: sdk__::async_provider::ConfinedModuleInit, config: t__::configuration::membership_alloc::Configuration) -> ::core::result::Result<Self, sdk__::failure::Failure>;
    /// Optional teardown hook run on the module thread during destroy step 2 (Fable S6).
    fn destroy(&self) {}
    /// Handles `discover` (`membership_alloc.discover`) asynchronously on the confined module thread.
    fn discover(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_alloc::DiscoverRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_alloc::DiscoverResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `peer_id` (`membership_alloc.peer_id`) asynchronously on the confined module thread.
    fn peer_id(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_alloc::PeerIdRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_alloc::PeerIdResponse, sdk__::failure::Failure>> + 'static>>;
    /// Handles `request` (`membership_alloc.request`) asynchronously on the confined module thread.
    fn request(self: ::std::rc::Rc<Self>, inv: sdk__::async_provider::Invocation, request: t__::membership_alloc::RequestRequest) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<t__::membership_alloc::RequestResponse, sdk__::failure::Failure>> + 'static>>;
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Discovery_status_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Discovery_status_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("none_advertising"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not_joined"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unavailable"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_alloc_Discovery_status_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Discovery_status_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Discovery_status_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_alloc::DiscoveryStatus as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Failure_kind_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Failure_kind_t>() };
    match s__.kind {
        0 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("auth_failed"))),
        1 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("failed"))),
        2 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("invalid_request"))),
        3 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("no_provider"))),
        4 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("not_submitted"))),
        5 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("refused"))),
        6 => ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::text("unconfirmed"))),
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_alloc_Failure_kind_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Failure_kind_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Failure_kind_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_alloc::FailureKind as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        2 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::None) }
        0 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::None) }
        6 => { d__.kind = 2; ::core::result::Result::Ok(::core::option::Option::None) }
        3 => { d__.kind = 3; ::core::result::Result::Ok(::core::option::Option::None) }
        5 => { d__.kind = 4; ::core::result::Result::Ok(::core::option::Option::None) }
        1 => { d__.kind = 5; ::core::result::Result::Ok(::core::option::Option::None) }
        4 => { d__.kind = 6; ::core::result::Result::Ok(::core::option::Option::None) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Candidate_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Candidate_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.addrs, s__.addrs_count)?; let mut out__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *s__.addrs.add(i__) }; out__.push(unsafe { sdk__::arena::in_text(el__)? }); } f__.entries.push((sdk__::cbor::Value::text("addrs"), sdk__::cbor::Value::Array(out__))); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Candidate_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Candidate_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("addrs").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_alloc_Multiaddr_t>(xs__.len())?; for (i__, x__) in xs__.iter().enumerate() { unsafe { *buf__.add(i__) = sdk__::convert::out_text(a__, x__)?; } } d__.addrs = buf__.cast_const(); d__.addrs_count = xs__.len(); f__.pc = 1; }
        1 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Failure_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Failure_t>() };
    loop { match f__.pc {
        0 => { if !s__.has_allocator_peer_id { f__.pc = 1; continue; } f__.entries.push((sdk__::cbor::Value::text("allocator_peer_id"), unsafe { sdk__::arena::in_text(s__.allocator_peer_id)? })); f__.pc = 1; }
        1 => { if !s__.has_discovered { f__.pc = 2; continue; } f__.entries.push((sdk__::cbor::Value::text("discovered"), sdk__::cbor::Value::Bool(s__.discovered))); f__.pc = 2; }
        2 => { if !s__.has_discovery { f__.pc = 4; continue; } f__.pc = 3; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Discovery_status_t, (&raw const s__.discovery).cast(), f__.depth + 1))); }
        3 => { f__.entries.push((sdk__::cbor::Value::text("discovery"), inc__.take().unwrap())); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("error"), unsafe { sdk__::arena::in_text(s__.error)? })); f__.pc = 5; }
        5 => { f__.pc = 6; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Failure_kind_t, (&raw const s__.kind).cast(), f__.depth + 1))); }
        6 => { f__.entries.push((sdk__::cbor::Value::text("kind"), inc__.take().unwrap())); f__.pc = 7; }
        7 => { if !s__.has_reason { f__.pc = 8; continue; } f__.entries.push((sdk__::cbor::Value::text("reason"), unsafe { sdk__::arena::in_text(s__.reason)? })); f__.pc = 8; }
        8 => { if !s__.has_unconfirmed { f__.pc = 9; continue; } f__.entries.push((sdk__::cbor::Value::text("unconfirmed"), sdk__::cbor::Value::Bool(s__.unconfirmed))); f__.pc = 9; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Failure_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Failure_t>() };
    loop { match f__.pc {
        0 => { let ::core::option::Option::Some(fv__) = f__.v.get("allocator_peer_id") else { d__.has_allocator_peer_id = false; f__.pc = 1; continue; }; d__.has_allocator_peer_id = true; d__.allocator_peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let ::core::option::Option::Some(fv__) = f__.v.get("discovered") else { d__.has_discovered = false; f__.pc = 2; continue; }; d__.has_discovered = true; d__.discovered = sdk__::convert::out_bool(fv__)?; f__.pc = 2; }
        2 => { let ::core::option::Option::Some(fv__) = f__.v.get("discovery") else { d__.has_discovery = false; f__.pc = 3; continue; }; d__.has_discovery = true; f__.pc = 3; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Discovery_status_t, fv__, (&raw mut d__.discovery).cast(), f__.depth + 1))); }
        3 => { let fv__ = f__.v.get("error").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.error = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("kind").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 5; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Failure_kind_t, fv__, (&raw mut d__.kind).cast(), f__.depth + 1))); }
        5 => { let ::core::option::Option::Some(fv__) = f__.v.get("reason") else { d__.has_reason = false; f__.pc = 6; continue; }; d__.has_reason = true; d__.reason = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("unconfirmed") else { d__.has_unconfirmed = false; f__.pc = 7; continue; }; d__.has_unconfirmed = true; d__.unconfirmed = sdk__::convert::out_bool(fv__)?; f__.pc = 7; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Peer_id_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Peer_id_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("peer_id"), unsafe { sdk__::arena::in_text(s__.peer_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 2; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Peer_id_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Peer_id_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Request_response_AR_Granted_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Request_response_AR_Granted_t>() };
    loop { match f__.pc {
        0 => { f__.entries.push((sdk__::cbor::Value::text("allocator_peer_id"), unsafe { sdk__::arena::in_text(s__.allocator_peer_id)? })); f__.pc = 1; }
        1 => { f__.entries.push((sdk__::cbor::Value::text("config_account"), unsafe { sdk__::arena::in_text(s__.config_account)? })); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("discovered"), sdk__::cbor::Value::Bool(s__.discovered))); f__.pc = 3; }
        3 => { f__.entries.push((sdk__::cbor::Value::text("id_commitment"), sdk__::cbor::Value::Bytes(s__.id_commitment[..32].to_vec()))); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("leaf_index"), sdk__::cbor::Value::Uint(s__.leaf_index))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 6; }
        6 => { if !s__.has_tx_hash { f__.pc = 7; continue; } f__.entries.push((sdk__::cbor::Value::text("tx_hash"), unsafe { sdk__::arena::in_text(s__.tx_hash)? })); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Request_response_AR_Granted_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Request_response_AR_Granted_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("allocator_peer_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.allocator_peer_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 1; }
        1 => { let fv__ = f__.v.get("config_account").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.config_account = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        2 => { let fv__ = f__.v.get("discovered").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.discovered = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let fv__ = f__.v.get("id_commitment").ok_or_else(|| ::std::string::String::from("missing field"))?; sdk__::convert::out_exact_bytes(fv__, &mut d__.id_commitment)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("leaf_index").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.leaf_index = sdk__::convert::out_u64(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        6 => { let ::core::option::Option::Some(fv__) = f__.v.get("tx_hash") else { d__.has_tx_hash = false; f__.pc = 7; continue; }; d__.has_tx_hash = true; d__.tx_hash = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Discover_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Discover_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Discover_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Discover_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Discover_response_AR_Ok_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Discover_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let n__ = sdk__::arena::counted(s__.candidates, s__.candidates_count)?; if n__ == 0 { f__.entries.push((sdk__::cbor::Value::text("candidates"), sdk__::cbor::Value::Array(::std::vec::Vec::new()))); f__.pc = 2; } else { f__.list = ::std::vec::Vec::with_capacity(n__); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Candidate_t, s__.candidates.cast(), f__.depth + 2))); } }
        1 => { if let ::core::option::Option::Some(v__) = inc__.take() { f__.list.push(v__); } if f__.i < s__.candidates_count { let idx__ = f__.i; f__.i += 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Candidate_t, unsafe { s__.candidates.add(idx__) }.cast(), f__.depth + 2))); } f__.entries.push((sdk__::cbor::Value::text("candidates"), sdk__::cbor::Value::Array(::core::mem::take(&mut f__.list)))); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("joined"), sdk__::cbor::Value::Bool(s__.joined))); f__.pc = 3; }
        3 => { if !s__.has_lookup_error { f__.pc = 4; continue; } f__.entries.push((sdk__::cbor::Value::text("lookup_error"), unsafe { sdk__::arena::in_text(s__.lookup_error)? })); f__.pc = 4; }
        4 => { f__.entries.push((sdk__::cbor::Value::text("peers"), sdk__::cbor::Value::Uint(u64::from(s__.peers)))); f__.pc = 5; }
        5 => { f__.entries.push((sdk__::cbor::Value::text("service_id"), unsafe { sdk__::arena::in_text(s__.service_id)? })); f__.pc = 6; }
        6 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 7; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Discover_response_AR_Ok_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Discover_response_AR_Ok_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("candidates").ok_or_else(|| ::std::string::String::from("missing field"))?; let xs__ = fv__.as_array().ok_or_else(|| ::std::string::String::from("expected list"))?; let buf__ = a__.list::<t__::C::logos_membership_alloc_Candidate_t>(xs__.len())?; d__.candidates = buf__.cast_const(); d__.candidates_count = xs__.len(); if xs__.is_empty() { f__.pc = 2; } else { f__.list_dst = buf__.cast(); f__.i = 1; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Candidate_t, &xs__[0], buf__.cast(), f__.depth + 2))); } }
        1 => { let xs__ = f__.v.get("candidates").and_then(sdk__::cbor::Value::as_array).ok_or_else(|| ::std::string::String::from("expected list"))?; if f__.i < xs__.len() { let idx__ = f__.i; f__.i += 1; let dst__ = unsafe { f__.list_dst.cast::<t__::C::logos_membership_alloc_Candidate_t>().add(idx__) }; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Candidate_t, &xs__[idx__], dst__.cast(), f__.depth + 2))); } f__.pc = 2; }
        2 => { let fv__ = f__.v.get("joined").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.joined = sdk__::convert::out_bool(fv__)?; f__.pc = 3; }
        3 => { let ::core::option::Option::Some(fv__) = f__.v.get("lookup_error") else { d__.has_lookup_error = false; f__.pc = 4; continue; }; d__.has_lookup_error = true; d__.lookup_error = sdk__::convert::out_text(a__, fv__)?; f__.pc = 4; }
        4 => { let fv__ = f__.v.get("peers").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.peers = sdk__::convert::out_u32(fv__)?; f__.pc = 5; }
        5 => { let fv__ = f__.v.get("service_id").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.service_id = sdk__::convert::out_text(a__, fv__)?; f__.pc = 6; }
        6 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 7; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Peer_id_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Peer_id_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Peer_id_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Peer_id_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Request_response_AR_Failed_t(f__: &mut sdk__::convert::InFrame, mut inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Request_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { f__.pc = 1; return ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Failure_t, (&raw const s__.failure).cast(), f__.depth + 1))); }
        1 => { f__.entries.push((sdk__::cbor::Value::text("failure"), inc__.take().unwrap())); f__.pc = 2; }
        2 => { f__.entries.push((sdk__::cbor::Value::text("status"), unsafe { sdk__::arena::in_text(s__.status)? })); f__.pc = 3; }
        _ => return ::core::result::Result::Ok(sdk__::convert::InAction::Done(sdk__::cbor::Value::Map(::core::mem::take(&mut f__.entries)))),
    } }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Request_response_AR_Failed_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Request_response_AR_Failed_t>() };
    loop { match f__.pc {
        0 => { let fv__ = f__.v.get("failure").ok_or_else(|| ::std::string::String::from("missing field"))?; f__.pc = 1; return ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Failure_t, fv__, (&raw mut d__.failure).cast(), f__.depth + 1))); }
        1 => { let fv__ = f__.v.get("status").ok_or_else(|| ::std::string::String::from("missing field"))?; d__.status = sdk__::convert::out_text(a__, fv__)?; f__.pc = 2; }
        _ => return ::core::result::Result::Ok(::core::option::Option::None),
    } }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Discover_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Discover_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Discover_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Discover_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_alloc_Discover_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Discover_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Discover_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_alloc::DiscoverResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Discover_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Discover_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Peer_id_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Peer_id_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Peer_id_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Peer_id_response_AR_Ok_t, (unsafe { &raw const s__.value.arm_Ok }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_alloc_Peer_id_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Peer_id_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Peer_id_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_alloc::PeerIdResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Peer_id_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Peer_id_response_AR_Ok_t, f__.v, (unsafe { &raw mut d__.value.arm_Ok }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

#[rustfmt::skip]
unsafe fn c_in_logos_membership_alloc_Request_response_t(f__: &mut sdk__::convert::InFrame, inc__: ::core::option::Option<sdk__::cbor::Value>) -> ::core::result::Result<sdk__::convert::InAction, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(sdk__::convert::InAction::Done(inc__.unwrap())); }
    let s__ = unsafe { &*f__.src.cast::<t__::C::logos_membership_alloc_Request_response_t>() };
    match s__.kind {
        0 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Request_response_AR_Failed_t, (unsafe { &raw const s__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { f__.pc = 1; ::core::result::Result::Ok(sdk__::convert::InAction::Push(sdk__::convert::InFrame::new(c_in_logos_membership_alloc_Request_response_AR_Granted_t, (unsafe { &raw const s__.value.arm_Granted }).cast(), f__.depth + 1))) }
        k__ => ::core::result::Result::Err(::std::format!("invalid discriminant {k__} for logos_membership_alloc_Request_response_t")),
    }
}

#[rustfmt::skip]
unsafe fn c_out_logos_membership_alloc_Request_response_t<'v>(a__: &mut sdk__::arena::CallArena, f__: &mut sdk__::convert::OutFrame<'v>) -> ::core::result::Result<::core::option::Option<sdk__::convert::OutFrame<'v>>, ::std::string::String> {
    sdk__::convert::depth_check(f__.depth)?;
    if f__.pc == 1 { return ::core::result::Result::Ok(::core::option::Option::None); }
    f__.pc = 1;
    let d__ = unsafe { &mut *f__.dst.cast::<t__::C::logos_membership_alloc_Request_response_t>() };
    let arm__ = sdk__::schema::select_arm(<t__::membership_alloc::RequestResponse as sdk__::typed::Typed>::schema(), f__.v).ok_or_else(|| ::std::string::String::from("no matching choice arm"))?;
    match arm__ {
        0 => { d__.kind = 0; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Request_response_AR_Failed_t, f__.v, (unsafe { &raw mut d__.value.arm_Failed }).cast(), f__.depth + 1))) }
        1 => { d__.kind = 1; ::core::result::Result::Ok(::core::option::Option::Some(sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Request_response_AR_Granted_t, f__.v, (unsafe { &raw mut d__.value.arm_Granted }).cast(), f__.depth + 1))) }
        _ => ::core::result::Result::Err(::std::string::String::from("unexpected choice arm")),
    }
}

/// Shared-mode runtime bridge for `logos_sdk::provider::SharedHooks<Runtime<M>>`.
#[derive(Debug)]
pub struct Runtime<M>(::core::marker::PhantomData<fn() -> M>);

#[rustfmt::skip]
impl<M: Provider> sdk__::provider::SharedRuntime for Runtime<M> {
    const DECLARES_EVENTS: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    type Instance = M;

    fn create(mut init: sdk__::provider::ModuleInit) -> ::core::result::Result<M, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::membership_alloc::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__)
    }

    fn destroy(instance: M) { M::destroy(instance); }

    fn dispatch(instance: &M, bare: &str, params: &[u8]) -> ::core::result::Result<::std::vec::Vec<u8>, sdk__::failure::Failure> {
        match bare {
            "discover" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_alloc::DiscoverRequest>(params, false)?;
                let resp__ = instance.discover(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_alloc::DiscoverResponse>(&resp__, false)
            }
            "peer_id" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_alloc::PeerIdRequest>(params, false)?;
                let resp__ = instance.peer_id(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_alloc::PeerIdResponse>(&resp__, false)
            }
            "request" => {
                let req__ = sdk__::provider::decode_request::<t__::membership_alloc::RequestRequest>(params, false)?;
                let resp__ = instance.request(req__)?;
                sdk__::provider::encode_checked_response::<t__::membership_alloc::RequestResponse>(&resp__, false)
            }
            _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {bare}"))),
        }
    }

    unsafe fn call(instance: &M, method: usize, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> sdk__::abi::LogosResult {
        match method {
            0 => {
                let out_6__: *mut t__::C::logos_membership_alloc_Discover_response_t = unsafe { *params[6].cast::<*mut t__::C::logos_membership_alloc_Discover_response_t>() };
                if out_6__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_type"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_tstr_size_0_256_t = unsafe { *params[3].cast::<*const t__::C::logos_tstr_size_0_256_t>() }; let lc__: usize = unsafe { *params[4].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.push((sdk__::cbor::Value::text("bootstrap_peers"), sdk__::cbor::Value::Array(xs__))); }
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("config"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::DiscoverRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.discover(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::DiscoverResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_6__: t__::C::logos_membership_alloc_Discover_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Discover_response_t, &resp_val__, (&raw mut loc_6__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_6__ = loc_6__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            1 => {
                let out_0__: *mut t__::C::logos_membership_alloc_Peer_id_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_alloc_Peer_id_response_t>() };
                if out_0__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::PeerIdRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.peer_id(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::PeerIdResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_alloc_Peer_id_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Peer_id_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_0__ = loc_0__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            2 => {
                let out_23__: *mut t__::C::logos_membership_alloc_Request_response_t = unsafe { *params[23].cast::<*mut t__::C::logos_membership_alloc_Request_response_t>() };
                if out_23__.is_null() { return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter"); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("allocator_multiaddr"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("allocator_peer_id"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.push((sdk__::cbor::Value::text("auth_args_json"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let bp__: t__::C::logos_bstr_size_0_4096_t = unsafe { *params[7].cast::<t__::C::logos_bstr_size_0_4096_t>() }; let bl__: usize = unsafe { *params[8].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("auth_payload"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? })); }
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[10].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_provider"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[11].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[12].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_type"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[13].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_tstr_size_0_256_t = unsafe { *params[14].cast::<*const t__::C::logos_tstr_size_0_256_t>() }; let lc__: usize = unsafe { *params[15].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.push((sdk__::cbor::Value::text("bootstrap_peers"), sdk__::cbor::Value::Array(xs__))); }
                    let pres__ = unsafe { *params[16].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[17].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("config"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[18].cast::<bool>() }; if pres__ { let val__: bool = unsafe { *params[19].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("discover"), sdk__::cbor::Value::Bool(val__))); }
                    let ptr__: *const [u8; 32] = unsafe { *params[20].cast::<*const [u8; 32]>() }; let ptr__ = sdk__::arena::present(ptr__)?; entries__.push((sdk__::cbor::Value::text("identity_commitment"), sdk__::cbor::Value::Bytes(unsafe { (&*ptr__)[..32].to_vec() })));
                    let pres__ = unsafe { *params[21].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[22].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("rate"), sdk__::cbor::Value::Uint(val__))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::RequestRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let resp__ = match instance.request(req__) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::RequestResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_23__: t__::C::logos_membership_alloc_Request_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Request_response_t, &resp_val__, (&raw mut loc_23__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *out_23__ = loc_23__; }
                unsafe { *response_owner = arena__.into_owner(); }
                sdk__::diag::ok_result()
            }
            _ => sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index"),
        }
    }
}

/// Confined-mode runtime bridge for `logos_sdk::async_provider::ConfinedHooks<ConfinedRuntime<M>>`.
pub struct ConfinedRuntime<M>(::std::rc::Rc<M>);

#[rustfmt::skip]
impl<M: ConfinedProvider> sdk__::async_provider::ConfinedRuntime for ConfinedRuntime<M> {
    const HAS_EVENTS: bool = false;
    const CONFIG_ROOTS: ::core::option::Option<sdk__::provider::ConfigurationRoots> = ::core::option::Option::Some(t__::configuration::ROOTS);
    const CONFIG_LIVE: bool = false;

    fn init(mut init: sdk__::async_provider::ConfinedModuleInit) -> ::core::result::Result<Self, sdk__::failure::Failure> {
        let raw__ = init.configuration.as_deref().ok_or_else(|| sdk__::failure::Failure::new(sdk__::failure::ErrorCode::InvalidParams, "the module declares a configuration"))?;
        let (cfg__, rev__) = sdk__::provider::check_configuration_input::<t__::configuration::membership_alloc::Configuration>(raw__, &t__::configuration::ROOTS)?;
        init.configuration_revision = ::core::option::Option::Some(rev__);
        M::init(init, cfg__).map(|m__| ConfinedRuntime(::std::rc::Rc::new(m__)))
    }

    fn destroy(&self) { self.0.destroy(); }

    fn dispatch_async(self: ::std::rc::Rc<Self>, method: ::std::string::String, params: ::std::vec::Vec<u8>, inv: sdk__::async_provider::Invocation) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = ::core::result::Result<(::std::vec::Vec<u8>, bool), sdk__::failure::Failure>> + 'static>> {
        ::std::boxed::Box::pin(async move {
            match method.as_str() {
                "discover" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_alloc::DiscoverRequest>(&params, false)?;
                    let resp__ = M::discover(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_alloc::DiscoverResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "peer_id" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_alloc::PeerIdRequest>(&params, false)?;
                    let resp__ = M::peer_id(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_alloc::PeerIdResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                "request" => {
                    let req__ = sdk__::provider::decode_request::<t__::membership_alloc::RequestRequest>(&params, false)?;
                    let resp__ = M::request(::std::rc::Rc::clone(&self.0), inv, req__).await?;
                    let bytes__ = sdk__::provider::encode_checked_response::<t__::membership_alloc::RequestResponse>(&resp__, false)?;
                    ::core::result::Result::Ok((bytes__, false))
                }
                _ => ::core::result::Result::Err(sdk__::failure::Failure::new(sdk__::failure::ErrorCode::MethodNotFound, ::std::format!("unknown method {method}"))),
            }
        })
    }

    unsafe fn call_typed(self: ::std::rc::Rc<Self>, method: usize, inv: sdk__::async_provider::Invocation, response_owner: *mut sdk__::abi::LogosResponseOwner, params: &[*const ::core::ffi::c_void]) -> ::std::pin::Pin<::std::boxed::Box<dyn ::core::future::Future<Output = sdk__::abi::LogosResult> + 'static>> {
        match method {
            0 => {
                let out_6__: *mut t__::C::logos_membership_alloc_Discover_response_t = unsafe { *params[6].cast::<*mut t__::C::logos_membership_alloc_Discover_response_t>() };
                if out_6__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_type"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_tstr_size_0_256_t = unsafe { *params[3].cast::<*const t__::C::logos_tstr_size_0_256_t>() }; let lc__: usize = unsafe { *params[4].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.push((sdk__::cbor::Value::text("bootstrap_peers"), sdk__::cbor::Value::Array(xs__))); }
                    let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("config"), unsafe { sdk__::arena::in_text(val__)? }));
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::DiscoverRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_6_addr__ = out_6__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::discover(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::DiscoverResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_6__: t__::C::logos_membership_alloc_Discover_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Discover_response_t, &resp_val__, (&raw mut loc_6__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *(out_6_addr__ as *mut t__::C::logos_membership_alloc_Discover_response_t) = loc_6__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            1 => {
                let out_0__: *mut t__::C::logos_membership_alloc_Peer_id_response_t = unsafe { *params[0].cast::<*mut t__::C::logos_membership_alloc_Peer_id_response_t>() };
                if out_0__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(::std::vec::Vec::new()))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::PeerIdRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_0_addr__ = out_0__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::peer_id(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::PeerIdResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_0__: t__::C::logos_membership_alloc_Peer_id_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Peer_id_response_t, &resp_val__, (&raw mut loc_0__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *(out_0_addr__ as *mut t__::C::logos_membership_alloc_Peer_id_response_t) = loc_0__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            2 => {
                let out_23__: *mut t__::C::logos_membership_alloc_Request_response_t = unsafe { *params[23].cast::<*mut t__::C::logos_membership_alloc_Request_response_t>() };
                if out_23__.is_null() { return ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "null output parameter") }); }
                let req_res__: ::core::result::Result<sdk__::cbor::Value, ::std::string::String> = (|| -> ::core::result::Result<sdk__::cbor::Value, ::std::string::String> {
                    let mut entries__ = ::std::vec::Vec::new();
                    let pres__ = unsafe { *params[0].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[1].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("allocator_multiaddr"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[2].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[3].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("allocator_peer_id"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[4].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_16384_t = unsafe { *params[5].cast::<t__::C::logos_tstr_size_0_16384_t>() }; entries__.push((sdk__::cbor::Value::text("auth_args_json"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[6].cast::<bool>() }; if pres__ { let bp__: t__::C::logos_bstr_size_0_4096_t = unsafe { *params[7].cast::<t__::C::logos_bstr_size_0_4096_t>() }; let bl__: usize = unsafe { *params[8].cast::<usize>() }; entries__.push((sdk__::cbor::Value::text("auth_payload"), unsafe { sdk__::arena::in_bytes(bp__, bl__)? })); }
                    let pres__ = unsafe { *params[9].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[10].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_provider"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[11].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_128_t = unsafe { *params[12].cast::<t__::C::logos_tstr_size_0_128_t>() }; entries__.push((sdk__::cbor::Value::text("auth_type"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[13].cast::<bool>() }; if pres__ { let lp__: *const t__::C::logos_tstr_size_0_256_t = unsafe { *params[14].cast::<*const t__::C::logos_tstr_size_0_256_t>() }; let lc__: usize = unsafe { *params[15].cast::<usize>() }; let n__ = sdk__::arena::counted(lp__, lc__)?; let mut xs__ = ::std::vec::Vec::with_capacity(n__); for i__ in 0..n__ { let el__ = unsafe { *lp__.add(i__) }; xs__.push(unsafe { sdk__::arena::in_text(el__)? }); } entries__.push((sdk__::cbor::Value::text("bootstrap_peers"), sdk__::cbor::Value::Array(xs__))); }
                    let pres__ = unsafe { *params[16].cast::<bool>() }; if pres__ { let val__: t__::C::logos_tstr_size_0_256_t = unsafe { *params[17].cast::<t__::C::logos_tstr_size_0_256_t>() }; entries__.push((sdk__::cbor::Value::text("config"), unsafe { sdk__::arena::in_text(val__)? })); }
                    let pres__ = unsafe { *params[18].cast::<bool>() }; if pres__ { let val__: bool = unsafe { *params[19].cast::<bool>() }; entries__.push((sdk__::cbor::Value::text("discover"), sdk__::cbor::Value::Bool(val__))); }
                    let ptr__: *const [u8; 32] = unsafe { *params[20].cast::<*const [u8; 32]>() }; let ptr__ = sdk__::arena::present(ptr__)?; entries__.push((sdk__::cbor::Value::text("identity_commitment"), sdk__::cbor::Value::Bytes(unsafe { (&*ptr__)[..32].to_vec() })));
                    let pres__ = unsafe { *params[21].cast::<bool>() }; if pres__ { let val__: u64 = unsafe { *params[22].cast::<u64>() }; entries__.push((sdk__::cbor::Value::text("rate"), sdk__::cbor::Value::Uint(val__))); }
                    ::core::result::Result::Ok(sdk__::cbor::Value::Map(entries__))
                })();
                let mut req_val__ = match req_res__ {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(e__) => return ::std::boxed::Box::pin(async move { sdk__::diag::fail(sdk__::failure::ErrorCode::InvalidParams, &e__) }),
                };
                let req__ = match sdk__::provider::validate_request_value::<t__::membership_alloc::RequestRequest>(&mut req_val__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return ::std::boxed::Box::pin(async move { sdk__::diag::failure_result(&f__) }),
                };
                let owner_addr__ = response_owner as usize;
                let out_23_addr__ = out_23__ as usize;
                let m__ = ::std::rc::Rc::clone(&self.0);
                ::std::boxed::Box::pin(async move {
                let resp__ = match M::request(m__, inv, req__).await {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut resp_val__ = match sdk__::provider::response_to_checked_value::<t__::membership_alloc::RequestResponse>(&resp__, false) {
                    ::core::result::Result::Ok(v__) => v__,
                    ::core::result::Result::Err(f__) => return sdk__::diag::failure_result(&f__),
                };
                let mut arena__ = sdk__::arena::CallArena::new();
                let mut loc_23__: t__::C::logos_membership_alloc_Request_response_t = unsafe { ::core::mem::zeroed() };
                let out_res__: ::core::result::Result<(), ::std::string::String> = (|a__: &mut sdk__::arena::CallArena| -> ::core::result::Result<(), ::std::string::String> {
                    unsafe { sdk__::convert::run_out(a__, sdk__::convert::OutFrame::new(c_out_logos_membership_alloc_Request_response_t, &resp_val__, (&raw mut loc_23__).cast(), 0)) }
                })(&mut arena__);
                if false { sdk__::wipe::Wipe::wipe(&mut resp_val__); }
                if let ::core::result::Result::Err(e__) = out_res__ {
                    return sdk__::diag::fail(sdk__::failure::ErrorCode::Module, &e__);
                }
                unsafe { *(out_23_addr__ as *mut t__::C::logos_membership_alloc_Request_response_t) = loc_23__; }
                unsafe { *(owner_addr__ as *mut sdk__::abi::LogosResponseOwner) = arena__.into_owner(); }
                sdk__::diag::ok_result()
                })
            }
            _ => ::std::boxed::Box::pin(async { sdk__::diag::fail(sdk__::failure::ErrorCode::Module, "unknown typed method index") }),
        }
    }
}
