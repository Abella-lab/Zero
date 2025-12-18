use std::sync::Arc;
use tract_onnx::prelude::*;
use crate::model::FraudModel;
use crate::api::{FraudRequest, FraudResponse};
use crate::error::AppError;
use crate::metrics::RequestTimer;

#[derive(Clone)]
pub struct FraudService {
    model: Arc<FraudModel>,
}

impl FraudService {
    pub fn new(model: Arc<FraudModel>) -> Self {
        Self { model }
    }

    pub async fn predict(&self, req: FraudRequest) -> Result<FraudResponse, AppError> {
        let timer = RequestTimer::new();
        let model = self.model.clone();
        
        // Validate input (example)
        if req.feature1.is_nan() || req.feature2.is_nan() || req.feature3.is_nan() {
            return Err(AppError::ValidationError("Features cannot be NaN".into()));
        }

        // Move CPU-intensive task to a blocking thread
        let result = tokio::task::spawn_blocking(move || {
            let input_data = vec![req.feature1, req.feature2, req.feature3];
            let input_tensor = tract_ndarray::Array2::from_shape_vec((1, 3), input_data)
                .map_err(|e| AppError::InferenceError(format!("Shape error: {}", e)))?
                .into_tensor();

            let outputs = model.run(tvec!(input_tensor.into()))
                .map_err(|e| AppError::InferenceError(format!("Run error: {}", e)))?;

            let score_tensor = outputs[0].to_array_view::<f32>()
                .map_err(|e| AppError::InferenceError(format!("Output cast error: {}", e)))?;
            let score = score_tensor[[0, 0]];
            
            Ok::<FraudResponse, AppError>(FraudResponse {
                is_fraud: score > 0.5,
                score,
            })
        }).await;

        match result {
            Ok(Ok(response)) => {
                tracing::info!("Inference completed in {:.2}ms", timer.elapsed_ms());
                Ok(response)
            },
            Ok(Err(e)) => Err(e),
            Err(e) => Err(AppError::InferenceError(format!("Task join error: {}", e))),
        }
    }
}
