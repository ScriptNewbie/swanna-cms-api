use laravel::model::{create, model};
use laravel::time::Timestamp;

#[model]
pub struct CustomButtonSetting {
    pub id: i64,
    #[default]
    pub enabled: bool,
    pub name: String,
    pub url: String,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
}

impl CustomButtonSetting {
    /// The table holds a single row, created on first use.
    pub async fn current() -> laravel::Result<Self> {
        if let Some(settings) = Self::query().first().await? {
            return Ok(settings);
        }

        create!(CustomButtonSetting {
            enabled: false,
            name: "",
            url: ""
        })
        .await
    }
}
