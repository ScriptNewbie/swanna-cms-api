use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::News;

#[laravel::input(fills = News)]
#[validate(authenticated)]
pub struct NewNews {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub content: String,
    #[validate(required, max_length(100))]
    pub author: String,
}

#[laravel::input(fills = News)]
#[validate(authenticated)]
pub struct EditNews {
    #[validate(required, max_length(255))]
    pub title: String,
    #[validate(required)]
    pub content: String,
}

pub async fn index() -> laravel::Result<Page> {
    let news = News::query().order_by(News::id.desc()).get().await?;

    Ok(inertia::render("News/Index", props! { news }))
}

pub async fn store(Valid(input): Valid<NewNews>) -> laravel::Result<Redirect> {
    create!(News { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn edit(news: News) -> Page {
    inertia::render("News/Edit", props! { news })
}

pub async fn update(mut news: News, Valid(input): Valid<EditNews>) -> laravel::Result<Redirect> {
    update!(news { ..input }).await?;

    Ok(Redirect::back())
}

pub async fn destroy(news: News) -> laravel::Result<Redirect> {
    news.delete().await?;

    Ok(Redirect::back())
}
