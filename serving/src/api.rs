use axum::{
    extract::State,
    Json,
    response::IntoResponse,
};
use serde::{Deserialize, Serialize};
use crate::service::FraudService;
use crate::error::AppError;

#[derive(Deserialize, Debug)]
pub struct FraudRequest {
    pub feature1: f32,
    pub feature2: f32,
    pub feature3: f32,
}

#[derive(Serialize, Debug)]
pub struct FraudResponse {
    pub is_fraud: bool,
    pub score: f32,
}

pub async fn predict_fraud(
    State(service): State<FraudService>,
    Json(payload): Json<FraudRequest>,
) -> Result<impl IntoResponse, AppError> {
    tracing::debug!("Received prediction request: {:?}", payload);

    let response = service.predict(payload).await?;

    Ok(Json(response))
}
