use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use tower::ServiceBuilder;
use tower_http::trace::TraceLayer;

use crate::api::handlers;
use crate::api::state::AppState;
use crate::security::auth_middleware;

pub fn create_router(state: AppState) -> Router {
    // Public routes (no auth required)
    let public_routes = Router::new()
        .route("/api-doc/openapi.json", get(openapi_spec))
        .route("/swagger-ui", get(swagger_ui));

    // Protected routes (auth required)
    let protected_routes = Router::new()
        .route("/verification/verify", post(handlers::verify_identity))
        .layer(middleware::from_fn(auth_middleware));

    // Combine routes
    Router::new()
        .merge(public_routes)
        .merge(protected_routes)
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .into_inner(),
        )
        .with_state(state)
}

// OpenAPI JSON endpoint
async fn openapi_spec() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "openapi": "3.0.3",
        "info": {
            "title": "Identity Verification API",
            "description": "Server-authoritative eKTP to selfie verification API. Designed for high-trust applications such as dating apps, fintech, and marketplaces.",
            "version": "1.0.0"
        },
        "servers": [
            {
                "url": "https://api.yourapp.com",
                "description": "Production"
            },
            {
                "url": "https://staging-api.yourapp.com",
                "description": "Staging"
            }
        ],
        "tags": [
            {
                "name": "Verification",
                "description": "Identity verification flow"
            }
        ],
        "security": [
            {
                "BearerAuth": []
            }
        ],
        "paths": {
            "/verification/verify": {
                "post": {
                    "tags": ["Verification"],
                    "summary": "Verify identity",
                    "description": "Uploads eKTP image and selfie frames, processes verification, and returns the result immediately. This is a synchronous operation that performs face matching and returns the verification status, score, and reason.",
                    "requestBody": {
                        "required": true,
                        "content": {
                            "multipart/form-data": {
                                "schema": {
                                    "type": "object",
                                    "required": ["ektp_image", "frames"],
                                    "properties": {
                                        "ektp_image": {
                                            "type": "string",
                                            "format": "binary",
                                            "description": "eKTP image file (JPEG, PNG)"
                                        },
                                        "frames": {
                                            "type": "array",
                                            "items": {
                                                "type": "string",
                                                "format": "binary"
                                            },
                                            "description": "Selfie frame images (at least one required, multiple frames recommended for better accuracy)"
                                        },
                                        "capture_metadata": {
                                            "type": "string",
                                            "description": "JSON string containing capture timing, motion vectors, and device metadata (optional)"
                                        }
                                    }
                                }
                            }
                        }
                    },
                    "responses": {
                        "200": {
                            "description": "Verification result",
                            "content": {
                                "application/json": {
                                    "schema": {
                                        "$ref": "#/components/schemas/VerificationResult"
                                    }
                                }
                            }
                        },
                        "400": {
                            "description": "Invalid request - missing required fields or invalid images"
                        },
                        "401": {
                            "description": "Unauthorized - missing or invalid Bearer token"
                        }
                    }
                }
            }
        },
        "components": {
            "securitySchemes": {
                "BearerAuth": {
                    "type": "http",
                    "scheme": "bearer",
                    "bearerFormat": "JWT"
                }
            },
            "schemas": {
                "VerificationResult": {
                    "type": "object",
                    "properties": {
                        "status": {
                            "type": "string",
                            "enum": ["PROCESSING", "VERIFIED", "RETRY", "FAILED"],
                            "example": "VERIFIED"
                        },
                        "score": {
                            "type": "number",
                            "format": "float",
                            "example": 0.71
                        },
                        "reason": {
                            "type": "string",
                            "example": "Face similarity above acceptance threshold"
                        }
                    }
                }
            }
        }
    }))
}

// Swagger UI endpoint
async fn swagger_ui() -> axum::response::Html<String> {
    let html = r#"
<!DOCTYPE html>
<html>
<head>
    <title>Identity Verification API - Swagger UI</title>
    <link rel="stylesheet" type="text/css" href="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui.css" />
    <style>
        html {
            box-sizing: border-box;
            overflow: -moz-scrollbars-vertical;
            overflow-y: scroll;
        }
        *, *:before, *:after {
            box-sizing: inherit;
        }
        body {
            margin:0;
            background: #fafafa;
        }
    </style>
</head>
<body>
    <div id="swagger-ui"></div>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-bundle.js"></script>
    <script src="https://unpkg.com/swagger-ui-dist@5.9.0/swagger-ui-standalone-preset.js"></script>
    <script>
        window.onload = function() {
            const ui = SwaggerUIBundle({
                url: "/api-doc/openapi.json",
                dom_id: '#swagger-ui',
                deepLinking: true,
                presets: [
                    SwaggerUIBundle.presets.apis,
                    SwaggerUIStandalonePreset
                ],
                plugins: [
                    SwaggerUIBundle.plugins.DownloadUrl
                ],
                layout: "StandaloneLayout",
                tryItOutEnabled: true
            });
        };
    </script>
</body>
</html>
"#;
    axum::response::Html(html.to_string())
}

