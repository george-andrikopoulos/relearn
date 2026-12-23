//! Types for the edge of an HTTP service on axum 0.8. Copy the files that you need.
//!
//! The state of the application gives an [`Edge`] (`impl FromRef<App> for Edge`); every extractor here reads it.
pub mod answer;
pub mod change;
pub mod client;
pub mod return_to;
pub mod server;
pub mod strict;
pub mod who;

use std::sync::Arc;
use tokio_util::task::TaskTracker;

/// What the service knows about its own place on the network. Built once, from the configuration.
#[derive(Clone)]
pub struct Edge {
    pub origins: Arc<who::Origins>,
    pub proxies: Arc<who::TrustedProxies>,
    pub session: Arc<dyn who::Session>,
    pub tasks: TaskTracker,
}
