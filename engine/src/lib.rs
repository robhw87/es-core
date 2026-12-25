#![forbid(unsafe_code)]
#![deny(clippy::all)]
#![warn(rust_2018_idioms)]

mod aggregate;
pub use aggregate::*;

mod boundary;
pub use boundary::*;

mod command;
pub use command::*;

mod command_bus;
pub use command_bus::*;

mod error;
pub use error::EngineError;

mod event;
pub use event::*;

mod event_sink;
pub use event_sink::*;

mod envelope;
pub use envelope::*;

mod store;
pub use store::*;

mod query;
pub use query::*;

//
// #[doc(hidden)]
// pub mod doc;
