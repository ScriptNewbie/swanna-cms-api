use laravel::model::model;
use laravel::time::civil::DateTime;

#[model(table = "news")]
pub struct News {
    pub id: i64,
    pub title: String,
    #[column("publicationDate")]
    #[serde(rename = "publicationDate")]
    #[default]
    pub publication_date: DateTime,
    pub author: String,
    pub content: String,
}

impl News {
    /// The date format the mobile app and the legacy page have always shown.
    pub fn display_date(&self) -> String {
        self.publication_date.strftime("%d/%m/%Y").to_string()
    }
}
