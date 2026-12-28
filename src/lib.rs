//! Static dispatch for RPC methods named `namespace::method`.

pub mod prelude;

mod dispatch;
pub use dispatch::Route;

mod dispatch_outcome;
pub use dispatch_outcome::DispatchOutcome;

mod handler;
pub use handler::{NeovimHandler, NeovimWriter};

mod router;
pub use router::Router;
