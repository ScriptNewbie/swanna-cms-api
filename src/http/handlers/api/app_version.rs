use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::AppConfig;

pub async fn show() -> laravel::Result<Json<Value>> {
    let config = AppConfig::current().await?;

    Ok(Json(json!({ "version": config.version })))
}
