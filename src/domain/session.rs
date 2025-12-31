use crate::domain::models::VerificationSession;
use crate::errors::AppError;
use dashmap::DashMap;
use std::sync::Arc;
use tokio::time::{interval, Duration};
use tracing::info;

pub struct SessionStore {
    sessions: Arc<DashMap<String, VerificationSession>>,
}

impl SessionStore {
    pub fn new() -> Self {
        let store = Self {
            sessions: Arc::new(DashMap::new()),
        };

        // Start cleanup task
        let sessions_clone = store.sessions.clone();
        tokio::spawn(async move {
            let mut interval = interval(Duration::from_secs(300)); // Cleanup every 5 minutes
            loop {
                interval.tick().await;
                let now = chrono::Utc::now();
                let expired: Vec<String> = sessions_clone
                    .iter()
                    .filter(|entry| entry.value().expires_at < now)
                    .map(|entry| entry.key().clone())
                    .collect();

                for id in expired {
                    sessions_clone.remove(&id);
                    info!("Removed expired session: {}", id);
                }
            }
        });

        store
    }

    pub fn create_session(&self, expiration_seconds: u64) -> VerificationSession {
        let session = VerificationSession::new(expiration_seconds);
        let id = session.id.clone();
        self.sessions.insert(id.clone(), session.clone());
        info!("Created session: {}", id);
        session
    }

    pub fn get_session(&self, id: &str) -> Option<VerificationSession> {
        self.sessions.get(id).map(|entry| entry.value().clone())
    }

    pub fn update_session<F>(&self, id: &str, f: F) -> Result<(), AppError>
    where
        F: FnOnce(&mut VerificationSession),
    {
        let mut session = self
            .sessions
            .get_mut(id)
            .ok_or_else(|| AppError::SessionNotFound(id.to_string()))?;

        if session.is_expired() {
            self.sessions.remove(id);
            return Err(AppError::SessionExpired(id.to_string()));
        }

        f(&mut session);
        Ok(())
    }

    pub fn remove_session(&self, id: &str) {
        self.sessions.remove(id);
        info!("Removed session: {}", id);
    }
}

