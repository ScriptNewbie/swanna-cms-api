use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::CustomButtonSetting;

pub async fn show() -> laravel::Result<Json<Value>> {
    let settings = CustomButtonSetting::current().await?;

    Ok(Json(json!({
        "enabled": settings.enabled,
        "name": settings.name,
        "url": settings.url,
    })))
}
