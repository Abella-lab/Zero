use tract_onnx::prelude::*;
use anyhow::Result;

pub type FraudModel = SimplePlan<TypedFact, Box<dyn TypedOp>, Graph<TypedFact, Box<dyn TypedOp>>>;

pub fn load_model(path: &str) -> Result<FraudModel> {
    tracing::info!("Loading model from {}", path);
    
    // Load the model
    let model = tract_onnx::onnx()
        .model_for_path(path)?
        .into_optimized()?
        .into_runnable()?;

    Ok(model)
}
