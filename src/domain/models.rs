use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartVerificationResponse {
    pub session_id: String,
    #[serde(with = "chrono::serde::ts_seconds_option")]
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadResponse {
    pub success: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum VerificationStatus {
    Processing,
    Verified,
    Retry,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub status: VerificationStatus,
    pub score: Option<f32>,
    pub reason: Option<String>,
}

#[derive(Debug, Clone)]
pub struct VerificationSession {
    pub id: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub ektp_image: Option<Vec<u8>>,
    pub selfie_frames: Vec<Vec<u8>>,
    pub capture_metadata: Option<String>,
    pub result: Option<VerificationResult>,
    pub processing: bool,
}

impl VerificationSession {
    pub fn new(expiration_seconds: u64) -> Self {
        let now = Utc::now();
        let expires_at = now + chrono::Duration::seconds(expiration_seconds as i64);

        Self {
            id: format!("verif_{}", Uuid::new_v4().simple()),
            created_at: now,
            expires_at,
            ektp_image: None,
            selfie_frames: Vec::new(),
            capture_metadata: None,
            result: None,
            processing: false,
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    pub fn is_ready_for_processing(&self) -> bool {
        self.ektp_image.is_some() && !self.selfie_frames.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CaptureMetadata {
    pub timestamps: Vec<u64>,
    pub motion_vectors: Option<Vec<f32>>,
    pub device_info: Option<DeviceInfo>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub platform: String,
    pub os_version: Option<String>,
    pub app_version: Option<String>,
}

