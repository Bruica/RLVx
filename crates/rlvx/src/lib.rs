//! RLVx (RLV Extended): Firestorm RLVa command engine.

pub mod commands;
pub mod dictionary;
pub mod engine;
pub mod fake;
pub mod host;
pub mod locks;
pub mod parse;
pub mod settings;
pub mod types;

pub use engine::Engine;
pub use fake::FakeHost;
pub use host::{Host, ObjectKind, WornItem};
pub use settings::Settings;
pub use types::{CmdRet, Command, ParamType};

pub const CRATE_NAME: &str = "RLVx";
pub const CRATE_TITLE: &str = "RLV Extended";
