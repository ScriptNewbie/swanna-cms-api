use laravel::model::{create, model};

#[model(table = "app_config")]
pub struct AppConfig {
    pub id: i64,
    pub version: String,
}

impl AppConfig {
    /// The table holds a single row, created on first use.
    pub async fn current() -> laravel::Result<Self> {
        if let Some(config) = Self::query().first().await? {
            return Ok(config);
        }

        create!(AppConfig { version: "1.0.0" }).await
    }
}
