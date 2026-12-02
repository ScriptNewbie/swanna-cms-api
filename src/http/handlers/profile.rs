use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateProfile {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = user))]
    email: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[validate(required, current_password)]
    password: Password,
}

pub async fn edit() -> Page {
    // TODO(auth): email verification was never enforced (User didn't implement MustVerifyEmail
    // in the PHP app), so the verification routes were dropped in the rewrite.
    inertia::render("Profile/Edit", props! { mustVerifyEmail => false })
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateProfile>,
) -> laravel::Result<Redirect> {
    if user.email != form.email {
        update!(user {
            email_verified_at: None::<Timestamp>
        })
        .await?;
    }

    update!(user {
        name: &form.name,
        email: &form.email
    })
    .await?;

    Ok(redirect!(edit))
}

pub async fn destroy(
    auth: Auth<User>,
    Authenticated(user): Authenticated<User>,
    Valid(_form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    auth.logout().await?;

    user.delete().await?;

    Ok(Redirect::to("/"))
}
