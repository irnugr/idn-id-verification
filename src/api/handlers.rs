use axum::{
    body::Body,
    extract::State,
    http::Request,
    Json,
};
use futures::{StreamExt, stream};
use multer::{Constraints, Multipart, SizeLimit};
use tracing::info;

use crate::api::state::AppState;
use crate::domain::models::VerificationResult;
use crate::errors::AppError;

// POST /verification/verify
pub async fn verify_identity(
    State(state): State<AppState>,
    request: Request<Body>,
) -> Result<Json<VerificationResult>, AppError> {
    info!("Starting identity verification");

    // Get content type
    let content_type = request
        .headers()
        .get(axum::http::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| {
            AppError::InvalidImage("Missing Content-Type header".to_string())
        })?;

    // Parse boundary
    let boundary = multer::parse_boundary(content_type).map_err(|e| {
        AppError::InvalidImage(format!("Failed to parse boundary: {}", e))
    })?;

    // Create constraints with increased limits (10MB per field)
    let size_limit = SizeLimit::new()
        .per_field(10 * 1024 * 1024) // 10MB per field (default)
        .for_field("ektp_image", 10 * 1024 * 1024) // 10MB for eKTP
        .for_field("frames", 10 * 1024 * 1024) // 10MB per frame
        .for_field("capture_metadata", 1024 * 1024) // 1MB for metadata
        .whole_stream(50 * 1024 * 1024); // 50MB total stream limit

    let constraints = Constraints::new().size_limit(size_limit);

    // Read the entire body into bytes (for large files, this is acceptable since we need all data anyway)
    let body_bytes = axum::body::to_bytes(request.into_body(), usize::MAX)
        .await
        .map_err(|e| AppError::InvalidImage(format!("Failed to read request body: {}", e)))?;

    // Create a single-item stream from the bytes
    let body_stream = stream::once(async move { Ok::<axum::body::Bytes, std::io::Error>(body_bytes) });

    // Create multipart with custom constraints
    let mut multipart = Multipart::with_constraints(body_stream, boundary, constraints);

    let mut ektp_image_data: Option<Vec<u8>> = None;
    let mut frames: Vec<Vec<u8>> = Vec::new();
    let mut capture_metadata: Option<String> = None;

    // Parse multipart form data
    while let Some(mut field) = multipart.next_field().await.map_err(|e| {
        AppError::InvalidImage(format!("Failed to parse multipart form data: {}. Make sure Content-Type is 'multipart/form-data' and files are properly attached.", e))
    })? {
        let field_name = field.name().unwrap_or("unknown");
        info!("Processing multipart field: {}", field_name);
        
        match field.name() {
            Some("ektp_image") => {
                // Read all bytes
                let data = field.bytes().await.map_err(|e| {
                    AppError::InvalidImage(format!("Failed to read eKTP image data: {}", e))
                })?;
                info!("Successfully read eKTP image ({} bytes)", data.len());
                ektp_image_data = Some(data.to_vec());
            }
            Some("frames") => {
                // Read all bytes
                let data = field.bytes().await.map_err(|e| {
                    AppError::InvalidImage(format!("Failed to read frame data: {}", e))
                })?;
                info!("Successfully read selfie frame ({} bytes)", data.len());
                frames.push(data.to_vec());
            }
            Some("capture_metadata") => {
                let data = field.text().await.map_err(|e| {
                    AppError::InvalidImage(format!("Failed to read metadata: {}", e))
                })?;
                info!("Successfully read capture metadata");
                capture_metadata = Some(data);
            }
            _ => {
                info!("Ignoring unknown field: {}", field_name);
            }
        }
    }

    // Validate required fields
    let ektp_image = ektp_image_data.ok_or_else(|| {
        AppError::InvalidImage("ektp_image field is required".to_string())
    })?;

    if frames.is_empty() {
        return Err(AppError::InvalidImage(
            "At least one selfie frame is required".to_string(),
        ));
    }

    // Validate images
    state
        .verification_engine
        .load_and_validate_image(&ektp_image)
        .map_err(|e| AppError::InvalidImage(format!("Invalid eKTP image: {}", e)))?;

    for (idx, frame_data) in frames.iter().enumerate() {
        state
            .verification_engine
            .load_and_validate_image(frame_data)
            .map_err(|e| {
                AppError::InvalidImage(format!("Invalid selfie frame {}: {}", idx, e))
            })?;
    }

    // Process verification synchronously
    info!("Processing verification with {} selfie frames", frames.len());
    let result = state
        .verification_engine
        .verify(&ektp_image, &frames)
        .await?;

    // Create a session for audit trail (internal use)
    let session = state
        .session_store
        .create_session(state.config.session.expiration_seconds);
    
    // Store data in session for audit purposes
    let _ = state.session_store.update_session(&session.id, |s| {
        s.ektp_image = Some(ektp_image);
        s.selfie_frames = frames;
        s.capture_metadata = capture_metadata;
        s.result = Some(result.clone());
    });

    info!(
        "Verification completed for session {}: {:?} (score: {:?})",
        session.id, result.status, result.score
    );
    Ok(Json(result))
}
