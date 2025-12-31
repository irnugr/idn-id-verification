use crate::config::VerificationConfig;
use crate::domain::models::VerificationResult;
use crate::errors::AppError;
use image::{DynamicImage, GenericImageView};
use std::sync::Arc;
use tracing::{info, warn};

pub struct VerificationEngine {
    config: VerificationConfig,
    // For now, we'll use a simple face detection approach
    // In production, you'd load an ONNX model here
    face_detector: Arc<dyn FaceDetector + Send + Sync>,
}

pub trait FaceDetector: Send + Sync {
    fn detect_faces(&self, image: &DynamicImage) -> Result<Vec<Face>, AppError>;
    fn extract_embedding(&self, image: &DynamicImage, face: &Face) -> Result<Vec<f32>, AppError>;
}

pub struct Face {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

// Simple face detector using basic image processing
// In production, replace with ONNX model-based detection
struct SimpleFaceDetector {
    min_face_size: u32,
}

impl FaceDetector for SimpleFaceDetector {
    fn detect_faces(&self, image: &DynamicImage) -> Result<Vec<Face>, AppError> {
        // This is a placeholder - in production, use a proper face detection model
        // For now, we'll assume the face is in the center of the image
        let (width, height) = image.dimensions();
        
        if width < self.min_face_size || height < self.min_face_size {
            return Err(AppError::FaceDetection(format!(
                "Image too small: {}x{}, minimum: {}x{}",
                width, height, self.min_face_size, self.min_face_size
            )));
        }

        // Simple heuristic: assume face is in center 60% of image
        let face_width = (width as f32 * 0.6) as u32;
        let face_height = (height as f32 * 0.6) as u32;
        let face_x = (width - face_width) / 2;
        let face_y = (height - face_height) / 2;

        Ok(vec![Face {
            x: face_x,
            y: face_y,
            width: face_width,
            height: face_height,
        }])
    }

    fn extract_embedding(&self, image: &DynamicImage, face: &Face) -> Result<Vec<f32>, AppError> {
        // Extract face region
        let face_image = image.crop_imm(face.x, face.y, face.width, face.height);
        
        // Resize to standard size for embedding
        let resized = face_image.resize_exact(112, 112, image::imageops::FilterType::Lanczos3);
        
        // Convert to RGB if needed
        let rgb = resized.to_rgb8();
        
        // Extract simple features (in production, use a face recognition model)
        // For now, we'll use a simple histogram-based approach
        let mut embedding = Vec::with_capacity(128);
        
        // Divide image into 8x8 grid and compute average RGB values
        let grid_size = 8;
        let cell_width = 112 / grid_size;
        let cell_height = 112 / grid_size;
        
        for row in 0..grid_size {
            for col in 0..grid_size {
                let mut r_sum = 0u32;
                let mut g_sum = 0u32;
                let mut b_sum = 0u32;
                let mut count = 0u32;
                
                for y in (row * cell_height)..((row + 1) * cell_height) {
                    for x in (col * cell_width)..((col + 1) * cell_width) {
                        if x < 112 && y < 112 {
                            let pixel = rgb.get_pixel(x, y);
                            r_sum += pixel[0] as u32;
                            g_sum += pixel[1] as u32;
                            b_sum += pixel[2] as u32;
                            count += 1;
                        }
                    }
                }
                
                if count > 0 {
                    embedding.push((r_sum as f32 / count as f32) / 255.0);
                    embedding.push((g_sum as f32 / count as f32) / 255.0);
                    embedding.push((b_sum as f32 / count as f32) / 255.0);
                } else {
                    embedding.push(0.0);
                    embedding.push(0.0);
                    embedding.push(0.0);
                }
            }
        }
        
        // Pad to 128 dimensions
        while embedding.len() < 128 {
            embedding.push(0.0);
        }
        
        // Normalize
        let norm: f32 = embedding.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for val in &mut embedding {
                *val /= norm;
            }
        }
        
        Ok(embedding)
    }
}

impl VerificationEngine {
    pub async fn new(config: VerificationConfig) -> Result<Self, AppError> {
        info!("Initializing verification engine with threshold: {}", config.similarity_threshold);
        
        let detector = Arc::new(SimpleFaceDetector {
            min_face_size: config.min_face_size,
        });

        Ok(Self {
            config,
            face_detector: detector,
        })
    }

    pub async fn verify(
        &self,
        ektp_image: &[u8],
        selfie_frames: &[Vec<u8>],
    ) -> Result<VerificationResult, AppError> {
        info!("Starting verification with {} selfie frames", selfie_frames.len());

        // Load and validate eKTP image
        let ektp_img = self.load_and_validate_image(ektp_image)?;
        
        // Detect face in eKTP
        let ektp_faces = self.face_detector.detect_faces(&ektp_img)?;
        if ektp_faces.is_empty() {
            return Err(AppError::FaceDetection("No face detected in eKTP image".to_string()));
        }
        
        let ektp_face = &ektp_faces[0];
        let ektp_embedding = self.face_detector.extract_embedding(&ektp_img, ektp_face)?;
        info!("Extracted eKTP face embedding: {} dimensions", ektp_embedding.len());

        // Process selfie frames
        let mut best_score = 0.0f32;
        let mut best_frame_idx = 0;

        for (idx, frame_data) in selfie_frames.iter().enumerate() {
            let selfie_img = self.load_and_validate_image(frame_data)?;
            let selfie_faces = self.face_detector.detect_faces(&selfie_img)?;
            
            if selfie_faces.is_empty() {
                warn!("No face detected in selfie frame {}", idx);
                continue;
            }

            let selfie_face = &selfie_faces[0];
            let selfie_embedding = self.face_detector.extract_embedding(&selfie_img, selfie_face)?;

            // Calculate cosine similarity
            let similarity = cosine_similarity(&ektp_embedding, &selfie_embedding);
            info!("Frame {} similarity: {:.3}", idx, similarity);

            if similarity > best_score {
                best_score = similarity;
                best_frame_idx = idx;
            }
        }

        // Make decision
        let status = if best_score >= self.config.similarity_threshold {
            info!("Verification PASSED with score: {:.3}", best_score);
            crate::domain::models::VerificationStatus::Verified
        } else if best_score >= self.config.similarity_threshold * 0.8 {
            info!("Verification RETRY with score: {:.3}", best_score);
            crate::domain::models::VerificationStatus::Retry
        } else {
            info!("Verification FAILED with score: {:.3}", best_score);
            crate::domain::models::VerificationStatus::Failed
        };

        let reason = match status {
            crate::domain::models::VerificationStatus::Verified => {
                Some(format!("Face similarity above acceptance threshold (best frame: {})", best_frame_idx))
            }
            crate::domain::models::VerificationStatus::Retry => {
                Some(format!("Face similarity below threshold but within retry range. Best score: {:.3}", best_score))
            }
            crate::domain::models::VerificationStatus::Failed => {
                Some(format!("Face similarity below acceptance threshold. Best score: {:.3}", best_score))
            }
            _ => None,
        };

        Ok(VerificationResult {
            status,
            score: Some(best_score),
            reason,
        })
    }

    pub fn load_and_validate_image(&self, data: &[u8]) -> Result<DynamicImage, AppError> {
        let img = image::load_from_memory(data)
            .map_err(|e| AppError::InvalidImage(format!("Failed to load image: {}", e)))?;

        let (width, height) = img.dimensions();
        
        if width > self.config.max_image_size || height > self.config.max_image_size {
            return Err(AppError::InvalidImage(format!(
                "Image too large: {}x{}, maximum: {}x{}",
                width, height, self.config.max_image_size, self.config.max_image_size
            )));
        }

        if width < self.config.min_face_size || height < self.config.min_face_size {
            return Err(AppError::InvalidImage(format!(
                "Image too small: {}x{}, minimum: {}x{}",
                width, height, self.config.min_face_size, self.config.min_face_size
            )));
        }

        Ok(img)
    }
}

fn cosine_similarity(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() {
        return 0.0;
    }

    let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();

    if norm_a == 0.0 || norm_b == 0.0 {
        return 0.0;
    }

    dot_product / (norm_a * norm_b)
}

