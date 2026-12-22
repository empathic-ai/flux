#![allow(warnings)]
#![feature(let_chains)]
#![feature(trait_alias)]
#![feature(unboxed_closures, tuple_trait)]
#![feature(string_remove_matches)]
#![feature(must_not_suspend)]
#![warn(must_not_suspend)]

// Also resolve macro expansions in our own library, integration tests, and doctests.
extern crate self as flux;

// Re-export the SDK used by the public database helpers so callers share its types.
#[cfg(feature = "surrealdb")]
pub use ::surrealdb as surrealdb_client;

#[cfg(feature = "tonic")]
pub mod service {
    use crate::prelude::*;

    include!(concat!(env!("OUT_DIR"), concat!("/", "flux.rs")));
    //tonic::include_proto!("flux");
}
#[cfg(feature = "tonic")]
pub use service::*;

#[cfg(feature = "client")]
pub mod client;
#[cfg(feature = "server")]
pub mod server;
#[cfg(all(feature = "http_server", not(target_arch = "wasm32")))]
pub mod web_host;

#[cfg(feature = "bevy_base")]
pub mod binding;
#[cfg(feature = "bevy_std")]
pub mod builder;
#[cfg(feature = "bevy_std")]
pub mod elements;

/// The project's icon set (MingCute) and per-icon overrides.
pub mod icons;

#[cfg(feature = "bevy_base")]
pub mod constants;
#[cfg(feature = "bevy_base")]
pub mod functions;
#[cfg(feature = "bevy_base")]
pub mod plugin;
#[cfg(feature = "bevy_reflect")]
pub mod types;

#[cfg(feature = "bevy_reflect")]
#[path = "plugin/multiplexer.rs"]
pub mod multiplexer;

#[cfg(feature = "bevy_reflect")]
pub mod serialization;

#[cfg(feature = "schema")]
pub mod schema;

#[cfg(feature = "bevy_reflect")]
pub mod rpc_protocol;

#[cfg(feature = "rpc")]
#[path = "plugin/rpc/peer.rs"]
pub mod rpc_peer;

#[cfg(feature = "rpc")]
pub mod rpc_auth;

#[cfg(feature = "rpc_secure")]
pub mod rpc_secure;

pub mod prelude {
    #[cfg(feature = "bevy_base")]
    pub use crate::binding::*;
    #[cfg(feature = "bevy_std")]
    pub use crate::builder::*;
    #[cfg(feature = "client")]
    pub use crate::client::*;
    #[cfg(feature = "bevy_base")]
    pub use crate::constants::*;
    #[cfg(feature = "bevy_std")]
    pub use crate::elements::*;
    pub use crate::icons::{Icon, IconStyle};
    #[cfg(feature = "bevy_base")]
    pub use crate::functions::*;
    #[cfg(feature = "bevy_reflect")]
    pub use crate::multiplexer::*;
    #[cfg(feature = "bevy_base")]
    pub use crate::plugin::*;
    #[cfg(feature = "bevy_reflect")]
    pub use crate::serialization::*;
    #[cfg(feature = "server")]
    pub use crate::server::*;
    #[cfg(feature = "bevy_reflect")]
    pub use crate::types::*;
    #[cfg(feature = "bevy_reflect")]
    pub use flux_core::prelude::*;
    #[cfg(feature = "bevy_reflect")]
    pub use flux_derive::*;
    pub use postcard::{from_bytes, to_allocvec};
    #[cfg(feature = "bevy_reflect")]
    pub use reflect_steroids::prelude::*;
}
