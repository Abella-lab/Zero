use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod api;
mod model;
mod service;
mod error;
mod metrics;

use service::FraudService;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "serving=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("Initializing Zero-Latency Inference Service...");

    // Load model
    let model_path = "../model_registry/model-fraud-v1.0.onnx";
    let model = match model::load_model(model_path) {
        Ok(m) => Arc::new(m),
        Err(e) => {
            tracing::error!("Failed to load model from {}: {}", model_path, e);
            std::process::exit(1);
        }
    };

    let service = FraudService::new(model);

    // Build our application with a route
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/v1/predict_fraud", post(api::predict_fraud))
        .with_state(service);

    // Run it
    let addr = SocketAddr::from(([0, 0, 0, 0], 3001));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "OK"
}
