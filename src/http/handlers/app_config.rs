use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::AppConfig;

#[laravel::input(fills = AppConfig)]
#[validate(authenticated)]
pub struct EditAppConfig {
    #[validate(required, max_length(255))]
    pub version: String,
}

pub async fn index() -> laravel::Result<Page> {
    let config = AppConfig::current().await?;

    Ok(inertia::render("AppConfig/Index", props! { config }))
}

pub async fn update(Valid(input): Valid<EditAppConfig>) -> laravel::Result<Redirect> {
    let mut config = AppConfig::current().await?;

    update!(config { ..input }).await?;

    Ok(Redirect::back())
}
