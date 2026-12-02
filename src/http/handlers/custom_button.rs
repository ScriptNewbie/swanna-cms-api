use laravel::model::update;
use laravel::prelude::*;

use crate::models::CustomButtonSetting;

#[laravel::input(fills = CustomButtonSetting)]
#[validate(authenticated)]
pub struct EditCustomButton {
    #[validate(required)]
    pub enabled: bool,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, max_length(500))]
    pub url: String,
}

pub async fn update(Valid(input): Valid<EditCustomButton>) -> laravel::Result<Redirect> {
    let mut settings = CustomButtonSetting::current().await?;

    update!(settings { ..input }).await?;

    Ok(Redirect::back())
}
