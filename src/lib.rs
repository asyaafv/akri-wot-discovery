//! Akri discovery handler for W3C Web of Things (WoT) devices.

pub mod discovery_handler;
pub mod fetch;
pub mod td;

/// The name an Akri Configuration uses to ask for this handler.
pub const DISCOVERY_HANDLER_NAME: &str = "wot";
