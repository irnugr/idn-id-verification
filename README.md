# IDN ID eKTP Verification API

A production-ready, server-authoritative identity verification backend that verifies whether a selfie matches the face on an Indonesian eKTP (electronic KTP).

## Features

- **Server-Authoritative**: All verification decisions are made on the server
- **CPU-Only Inference**: No GPU required, runs efficiently on CPU
- **Privacy-Aware**: Images are processed in-memory and not persisted
- **Auditable**: Complete session tracking and verification results
- **Production-Ready**: Built with Rust for performance and safety
- **OpenAPI Compliant**: Strictly implements the provided OpenAPI 3.0 specification
- **Interactive API Documentation**: Built-in Swagger UI for easy API exploration and testing
- **Postman Collection**: Ready-to-use Postman collection with pre-configured requests and tests
- **Modular Architecture**: Clean separation of concerns with organized module structure

## Architecture

- **Framework**: Axum (async Rust web framework)
- **Face Recognition**: Custom CPU-based face detection and embedding extraction
- **Session Management**: In-memory session store with automatic expiration
- **Authentication**: JWT Bearer token authentication
- **Deployment**: Docker-ready with multi-stage builds
- **API Documentation**: Interactive Swagger UI with OpenAPI 3.0 specification

### Project Structure

The codebase follows a clean, modular architecture:

```
src/
├── main.rs                    # Application entry point
├── config.rs                  # Configuration management
│
├── api/                       # API layer
│   ├── handlers.rs           # Request handlers
│   ├── routes.rs             # Route definitions + Swagger UI
│   └── state.rs               # Application state
│
├── domain/                    # Domain layer
│   ├── models.rs             # Domain models (sessions, responses)
│   └── session.rs            # Session management
│
├── biometrics/               # Biometrics/ML layer
│   └── verification.rs        # Face verification engine
│
├── errors/                   # Error handling
│   └── app_error.rs          # Application error types
│
├── logger/                   # Logging
│   └── setup.rs              # Logger initialization
│
└── security/                 # Security layer
    └── jwt.rs                 # JWT authentication middleware
```

This structure provides:
- **Separation of Concerns**: Clear boundaries between API, domain, and infrastructure layers
- **Testability**: Each module can be tested independently
- **Maintainability**: Easy to locate and modify specific functionality
- **Scalability**: Simple to add new features without affecting existing code

## API Endpoints

### Documentation Endpoints

- **GET `/swagger-ui`** - Interactive Swagger UI for API exploration (no auth required)
- **GET `/api-doc/openapi.json`** - OpenAPI 3.0 specification in JSON format (no auth required)

### Verification Endpoints

All verification endpoints require Bearer token authentication.

### POST `/verification/verify`
Single endpoint that handles the complete verification flow: uploads eKTP and selfie images, processes verification, and returns the result immediately.

**Request:** `multipart/form-data` with:
- `ektp_image`: eKTP image file (required) - JPEG or PNG format
- `frames`: Selfie frame image files (required, at least one) - Can upload multiple frames for better accuracy
- `capture_metadata`: JSON string (optional) - Contains capture timing, motion vectors, and device metadata

**Example Request:**
```bash
curl -X POST http://localhost:3000/verification/verify \
  -H "Authorization: Bearer your-token" \
  -F "ektp_image=@/path/to/ektp.jpg" \
  -F "frames=@/path/to/selfie1.jpg" \
  -F "frames=@/path/to/selfie2.jpg" \
  -F "capture_metadata='{\"timestamps\":[1234567890]}'"
```

**Response:**
```json
{
  "status": "VERIFIED",
  "score": 0.71,
  "reason": "Face similarity above acceptance threshold"
}
```

**Status values:**
- `VERIFIED`: Verification passed (score ≥ threshold)
- `RETRY`: Verification failed but within retry range (score ≥ threshold × 0.8)
- `FAILED`: Verification failed (score < threshold × 0.8)

**Note:** This is a synchronous operation. The verification result is returned immediately after processing. Sessions are created internally for audit trail purposes but are not exposed to the client.

## Getting Started

### Prerequisites

- Rust 1.83+ (for local development)
- Docker and Docker Compose (for containerized deployment)

### Local Development

1. Clone the repository:
```bash
git clone <repository-url>
cd idn-id-verification
```

2. Copy environment variables:
```bash
cp .env.example .env
```

3. Update `.env` with your configuration:
```bash
JWT_SECRET=your-secret-key
SIMILARITY_THRESHOLD=0.65
```

4. Run the server:
```bash
cargo run --release
```

The server will start on `http://localhost:3000`.

**Access Swagger UI:**
- Open your browser and navigate to `http://localhost:3000/swagger-ui`
- Explore and test all API endpoints interactively
- View the OpenAPI specification at `http://localhost:3000/api-doc/openapi.json`

### Docker Deployment

1. Build and run with Docker Compose:
```bash
docker-compose up --build
```

2. Or build and run manually:
```bash
docker build -t idn-id-verification .
docker run -p 3000:3000 \
  -e JWT_SECRET=your-secret-key \
  -e SIMILARITY_THRESHOLD=0.65 \
  idn-id-verification
```

## Configuration

### Environment Variables

- `PORT`: Server port (default: 3000)
- `RUST_LOG`: Logging level (default: info)
- `JWT_SECRET`: Secret key for JWT token validation
- `SIMILARITY_THRESHOLD`: Face similarity threshold (0.0-1.0, default: 0.65)
- `SESSION_EXPIRATION_SECONDS`: Session expiration time in seconds (default: 3600)

### Verification Settings

- **Similarity Threshold**: Controls how similar faces must be to pass verification
  - Higher values (0.7-0.9): More strict, fewer false positives
  - Lower values (0.5-0.65): More lenient, fewer false negatives
- **Session Expiration**: Default 1 hour, configurable per session

## Face Verification Algorithm

The current implementation uses a simple but effective approach:

1. **Face Detection**: Detects faces in both eKTP and selfie images
2. **Feature Extraction**: Extracts 128-dimensional embeddings from detected faces
3. **Similarity Calculation**: Computes cosine similarity between embeddings
4. **Decision Logic**:
   - Score ≥ threshold: `VERIFIED`
   - Score ≥ threshold × 0.8: `RETRY`
   - Score < threshold × 0.8: `FAILED`

### Production Considerations

For production use, consider:

1. **Replace Face Detection**: The current implementation uses a simple heuristic. Replace with:
   - ONNX Runtime with a pre-trained face detection model (MTCNN, RetinaFace)
   - ONNX Runtime with a face recognition model (ArcFace, FaceNet)

2. **Model Loading**: Download and cache face recognition models at startup

3. **Performance**: Current implementation is CPU-only. For higher throughput:
   - Add request queuing
   - Implement batch processing
   - Consider GPU acceleration if needed

4. **Storage**: For production, consider:
   - Persistent session storage (Redis, PostgreSQL)
   - Image storage for audit trails (S3, local filesystem)
   - Database for verification history

5. **Security**:
   - Implement proper JWT validation
   - Add rate limiting
   - Implement request signing
   - Add IP whitelisting for internal endpoints

## API Documentation

### Postman Collection

A complete Postman collection is available for easy API testing:

1. **Import the Collection**: 
   - Open Postman
   - Click "Import" → Select `postman_collection.json` from the project root
   - Or import directly from the file: `postman_collection.json`

2. **Configure Variables**:
   - `base_url`: Set to `http://localhost:3000` (default)
   - `bearer_token`: Set to your Bearer token (default: `test-token` for testing)
   - `session_id`: Automatically set after creating a verification session

3. **Features**:
   - Pre-configured authentication headers
   - Automatic session ID extraction and reuse
   - Test scripts for response validation
   - Organized into folders (Verification, Internal, Documentation)
   - Example requests with proper formatting

**Collection includes:**
- ✅ All verification endpoints
- ✅ Internal processing endpoint
- ✅ Documentation endpoints
- ✅ Automatic variable management
- ✅ Response validation tests

### Swagger UI

The easiest way to explore and test the API is through the interactive Swagger UI:

1. Start the server: `cargo run --release` or `docker-compose up`
2. Open your browser: `http://localhost:3000/swagger-ui`
3. Click "Authorize" and enter your Bearer token
4. Explore endpoints, view schemas, and test requests directly from the browser

### OpenAPI Specification

The complete OpenAPI 3.0 specification is available at:
- JSON format: `http://localhost:3000/api-doc/openapi.json`
- Can be imported into Postman, Insomnia, or other API clients

## Testing

### Using Postman Collection (Recommended)

1. Import `postman_collection.json` into Postman
2. Set collection variables:
   - `base_url`: `http://localhost:3000`
   - `bearer_token`: Your Bearer token (or `test-token` for testing)
3. Use the "Verify Identity" request:
   - Select eKTP image file in the `ektp_image` field
   - Select one or more selfie frame images in the `frames` fields
   - Optionally add `capture_metadata` as JSON string
   - Send request - result is returned immediately

The collection includes automatic test scripts for response validation.

### Using Swagger UI

1. Navigate to `http://localhost:3000/swagger-ui`
2. Click "Authorize" and enter your Bearer token
3. Test endpoints directly from the browser interface

### Using cURL

Single request example:

```bash
# Verify identity (complete flow in one request)
curl -X POST http://localhost:3000/verification/verify \
  -H "Authorization: Bearer your-token" \
  -F "ektp_image=@/path/to/ektp.jpg" \
  -F "frames=@/path/to/selfie1.jpg" \
  -F "frames=@/path/to/selfie2.jpg" \
  -F "capture_metadata='{\"timestamps\":[1234567890],\"device_info\":{\"platform\":\"iOS\"}}'"
```

The response will contain the verification result immediately:
```json
{
  "status": "VERIFIED",
  "score": 0.71,
  "reason": "Face similarity above acceptance threshold"
}
```

## Development

### Module Organization

The codebase is organized into clear modules:

- **`api/`**: HTTP handlers, routes, and application state
  - `handlers.rs`: Request handlers for each endpoint
  - `routes.rs`: Route definitions and Swagger UI setup
  - `state.rs`: Shared application state

- **`domain/`**: Business logic and domain models
  - `models.rs`: Data structures (sessions, responses, status enums)
  - `session.rs`: Session store with automatic expiration

- **`biometrics/`**: Face verification engine
  - `verification.rs`: Face detection, embedding extraction, and similarity matching

- **`errors/`**: Centralized error handling
  - `app_error.rs`: Application-specific error types with HTTP status mapping

- **`logger/`**: Logging infrastructure
  - `setup.rs`: Tracing subscriber configuration

- **`security/`**: Authentication and authorization
  - `jwt.rs`: JWT Bearer token validation middleware

### Adding New Features

1. **New API Endpoint**: Add handler in `api/handlers.rs`, add route in `api/routes.rs`
2. **New Domain Model**: Add to `domain/models.rs`
3. **New Error Type**: Add to `errors/app_error.rs`
4. **New Verification Logic**: Extend `biometrics/verification.rs`

### Building

```bash
# Development build
cargo build

# Release build
cargo build --release

# Run tests
cargo test

# Check for issues
cargo clippy
```

## Contact me
irfan.dwiaji@gmail.com
