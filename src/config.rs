use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub auth: AuthConfig,
    pub verification: VerificationConfig,
    pub session: SessionConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
    pub jwt_secret: String,
    pub jwt_issuer: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationConfig {
    pub similarity_threshold: f32,
    pub min_face_size: u32,
    pub max_image_size: u32,
    pub model_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub expiration_seconds: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig {
                host: "0.0.0.0".to_string(),
                port: 3000,
            },
            auth: AuthConfig {
                jwt_secret: std::env::var("JWT_SECRET")
                    .unwrap_or_else(|_| "your-secret-key-change-in-production".to_string()),
                jwt_issuer: "idn-id-verification".to_string(),
            },
            verification: VerificationConfig {
                similarity_threshold: 0.65,
                min_face_size: 100,
                max_image_size: 4096,
                model_path: None,
            },
            session: SessionConfig {
                expiration_seconds: 3600, // 1 hour
            },
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        // Try to load from config file, fallback to defaults + env vars
        let mut config = Self::default();

        // Override with environment variables if present
        if let Ok(port) = std::env::var("PORT") {
            config.server.port = port.parse()?;
        }

        if let Ok(threshold) = std::env::var("SIMILARITY_THRESHOLD") {
            config.verification.similarity_threshold = threshold.parse()?;
        }

        if let Ok(expiration) = std::env::var("SESSION_EXPIRATION_SECONDS") {
            config.session.expiration_seconds = expiration.parse()?;
        }

        Ok(config)
    }
}

