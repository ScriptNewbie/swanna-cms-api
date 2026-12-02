use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::db;
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::models::User;

/// Authenticates API requests with personal access tokens created by Laravel Sanctum in the PHP
/// app, so tokens issued before the rewrite keep working.
///
/// Sanctum tokens look like `{id}|{secret}` and the `personal_access_tokens` table stores the
/// SHA-256 of the secret. Like Sanctum, a token without the `{id}|` prefix is looked up by hash.
///
/// TODO(auth): the PHP app had no way to issue tokens either, and this guard doesn't check token
/// abilities or update `last_used_at` like Sanctum did. Also note that Sanctum accepted the
/// session cookie on `auth:sanctum` routes for first-party SPAs (when `SANCTUM_STATEFUL_DOMAINS`
/// matched). API routes have no session in Laravel Rust, so `/api/user` now needs a bearer token.
#[singleton]
pub struct SanctumTokens;

const TOKENABLE_TYPE: &str = "App\\Models\\User";

impl RequestGuard for SanctumTokens {
    type User = User;

    async fn user(&self, request: &Request) -> laravel::Result<Option<User>> {
        let Some(bearer) = request.bearer_token() else {
            return Ok(None);
        };

        let (id, secret) = match bearer.split_once('|') {
            Some((id, secret)) => (id.parse::<i64>().ok(), secret),
            None => (None, bearer),
        };

        let hash = hex::encode(Sha256::digest(secret));

        // `expires_at` is a `timestamp without time zone` that Laravel PHP wrote in UTC...
        let now = laravel::now().datetime();

        let user_id = match id {
            Some(id) => {
                db::query!(
                    "SELECT tokenable_id FROM personal_access_tokens
                     WHERE id = {id} AND token = {hash} AND tokenable_type = {TOKENABLE_TYPE}
                       AND (expires_at IS NULL OR expires_at > {now})"
                )
                .scalar::<i64>()
                .await?
            }
            None => {
                db::query!(
                    "SELECT tokenable_id FROM personal_access_tokens
                     WHERE token = {hash} AND tokenable_type = {TOKENABLE_TYPE}
                       AND (expires_at IS NULL OR expires_at > {now})"
                )
                .scalar::<i64>()
                .await?
            }
        };

        match user_id {
            Some(user_id) => User::find(user_id).await,
            None => Ok(None),
        }
    }
}
