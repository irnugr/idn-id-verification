mod api;
mod biometrics;
mod config;
mod domain;
mod errors;
mod logger;
mod security;

use std::sync::Arc;

use crate::api::create_router;
use crate::api::state::AppState;
use crate::biometrics::VerificationEngine;
use crate::config::Config;
use crate::domain::SessionStore;
use crate::logger::init_logger;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    init_logger();

    // Load configuration
    let config = Config::load()?;
    tracing::info!("Configuration loaded: {:?}", config);

    // Extract server config before moving config
    let server_host = config.server.host.clone();
    let server_port = config.server.port;

    // Initialize session store
    let session_store = Arc::new(SessionStore::new());

    // Initialize verification engine
    let verification_engine = Arc::new(
        VerificationEngine::new(config.verification.clone())
            .await
            .map_err(|e| anyhow::anyhow!("Failed to initialize verification engine: {}", e))?,
    );

    // Build application state
    let app_state = AppState {
        config: Arc::new(config),
        session_store,
        verification_engine,
    };

    // Build router
    let app = create_router(app_state);

    // Start server
    let addr = format!("{}:{}", server_host, server_port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Server listening on http://{}", addr);
    tracing::info!("Swagger UI available at http://{}/swagger-ui", addr);
    tracing::info!("OpenAPI spec available at http://{}/api-doc/openapi.json", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
