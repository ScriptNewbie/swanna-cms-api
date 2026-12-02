use laravel::prelude::*;
use serde::Serialize;

use crate::models::News;

/// The shape the mobile app reads: no author, and the date as `dd/mm/yyyy`.
#[derive(Serialize)]
pub struct PublicNews {
    id: i64,
    title: String,
    #[serde(rename = "publicationDate")]
    publication_date: String,
    content: String,
}

pub async fn index() -> laravel::Result<Json<Vec<PublicNews>>> {
    let news = News::query().order_by(News::id.desc()).limit(10).get().await?;

    Ok(Json(
        news.into_iter()
            .map(|news| PublicNews {
                publication_date: news.display_date(),
                id: news.id,
                title: news.title,
                content: news.content,
            })
            .collect(),
    ))
}
