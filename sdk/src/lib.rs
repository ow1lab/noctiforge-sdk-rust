#[cfg(any(target_arch = "wasm32", test))]
mod handler;

#[doc(hidden)]
pub mod runtime;

pub use noctiforge_protocol::invocation::{Context, Problem};
pub use noctiforge_sdk_macros::handler;
