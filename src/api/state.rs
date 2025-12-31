use crate::biometrics::VerificationEngine;
use crate::config::Config;
use crate::domain::SessionStore;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub session_store: Arc<SessionStore>,
    pub verification_engine: Arc<VerificationEngine>,
}

