pub mod embedded;
pub mod routes;
pub mod routes_ops;
pub mod state;
pub mod ws;

pub use routes::build_router;
pub use state::{DaemonState, SelfTestReport, StreamFrame};
