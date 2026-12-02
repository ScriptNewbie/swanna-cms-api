use laravel::cache;
use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::config::services::GoogleDrive as Config;

const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const FILES_URL: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOAD_URL: &str = "https://www.googleapis.com/upload/drive/v3/files";
const FOLDER_MIME_TYPE: &str = "application/vnd.google-apps.folder";

/// The few Google Drive operations the announcements archive needs: check whether a file exists
/// in a folder and upload a file to it. Laravel Rust has no custom storage drivers, so this
/// replaces the PHP app's Flysystem Google Drive adapter.
pub struct GoogleDrive {
    config: Config,
}

impl GoogleDrive {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Whether `folder` (a path such as `swanna-cms/ogloszenia`) holds a file named `name`.
    pub async fn exists(&self, folder: &str, name: &str) -> laravel::Result<bool> {
        let token = self.access_token().await?;

        let Some(parent) = self.find_folder(&token, folder, false).await? else {
            return Ok(false);
        };

        Ok(self.find(&token, &parent, name, None).await?.is_some())
    }

    /// Uploads `contents` as `name` into `folder`, creating missing folders along the way.
    pub async fn put(&self, folder: &str, name: &str, contents: &[u8], mime_type: &str) -> laravel::Result<()> {
        let token = self.access_token().await?;
        let parent = self
            .find_folder(&token, folder, true)
            .await?
            .expect("folders are created when missing");

        let metadata = json!({ "name": name, "parents": [parent] }).to_string();
        let (body, content_type) = multipart_related(&metadata, contents, mime_type);

        client::post(UPLOAD_URL)
            .token(&token)
            .query([("uploadType", "multipart"), ("supportsAllDrives", "true")])
            .body(body, content_type)
            .ensure_successful()
            .await?;

        Ok(())
    }

    /// Walks `path` from the drive's root, returning the last folder's ID...
    async fn find_folder(&self, token: &str, path: &str, create: bool) -> laravel::Result<Option<String>> {
        let mut parent = self.root();

        for name in path.split('/').filter(|segment| !segment.is_empty()) {
            parent = match self.find(token, &parent, name, Some(FOLDER_MIME_TYPE)).await? {
                Some(id) => id,
                None if create => self.create_folder(token, &parent, name).await?,
                None => return Ok(None),
            };
        }

        Ok(Some(parent))
    }

    async fn find(
        &self,
        token: &str,
        parent: &str,
        name: &str,
        mime_type: Option<&str>,
    ) -> laravel::Result<Option<String>> {
        let mut q = format!(
            "name = '{}' and '{}' in parents and trashed = false",
            escape(name),
            escape(parent)
        );

        if let Some(mime_type) = mime_type {
            q.push_str(&format!(" and mimeType = '{mime_type}'"));
        }

        let mut request = client::get(FILES_URL).token(token).query([
            ("q", q.as_str()),
            ("fields", "files(id)"),
            ("pageSize", "1"),
            ("supportsAllDrives", "true"),
            ("includeItemsFromAllDrives", "true"),
        ]);

        if let Some(drive_id) = &self.config.team_drive_id {
            request = request.query([("corpora", "drive"), ("driveId", drive_id.as_str())]);
        }

        let list: FileList = request.ensure_successful().await?.json()?;

        Ok(list.files.into_iter().next().map(|file| file.id))
    }

    async fn create_folder(&self, token: &str, parent: &str, name: &str) -> laravel::Result<String> {
        let folder: File = client::post(FILES_URL)
            .token(token)
            .query([("supportsAllDrives", "true"), ("fields", "id")])
            .json(json!({ "name": name, "mimeType": FOLDER_MIME_TYPE, "parents": [parent] }))
            .ensure_successful()
            .await?
            .json()?;

        Ok(folder.id)
    }

    /// "My Drive", or the shared drive when one is configured...
    fn root(&self) -> String {
        self.config.team_drive_id.clone().unwrap_or_else(|| "root".to_owned())
    }

    /// Exchanges the refresh token for an access token, caching it so most requests skip
    /// Google's OAuth endpoint.
    async fn access_token(&self) -> laravel::Result<String> {
        let (Some(client_id), Some(client_secret), Some(refresh_token)) = (
            &self.config.client_id,
            &self.config.client_secret,
            &self.config.refresh_token,
        ) else {
            return Err(laravel::Error::msg(
                "GOOGLE_DRIVE_CLIENT_ID, GOOGLE_DRIVE_CLIENT_SECRET and GOOGLE_DRIVE_REFRESH_TOKEN must be set.",
            ));
        };

        let key = format!(
            "google_drive_access_token:{}",
            hex::encode(Sha256::digest(refresh_token))
        );

        if let Some(token) = cache::get::<String>(&key).await? {
            return Ok(token);
        }

        let token: AccessToken = client::post(TOKEN_URL)
            .form([
                ("client_id", client_id.as_str()),
                ("client_secret", client_secret.as_str()),
                ("refresh_token", refresh_token.as_str()),
                ("grant_type", "refresh_token"),
            ])
            .ensure_successful()
            .await?
            .json()?;

        let lifetime = (token.expires_in - 300).max(60);
        cache::put(&key, &token.access_token, lifetime.seconds()).await?;

        Ok(token.access_token)
    }
}

#[derive(Deserialize)]
struct AccessToken {
    access_token: String,
    expires_in: i64,
}

#[derive(Deserialize)]
struct FileList {
    files: Vec<File>,
}

#[derive(Deserialize)]
struct File {
    id: String,
}

fn escape(value: &str) -> String {
    value.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Drive's multipart upload takes the file's JSON metadata and its contents in one
/// `multipart/related` body, which the HTTP client doesn't build itself.
fn multipart_related(metadata: &str, contents: &[u8], mime_type: &str) -> (Vec<u8>, String) {
    let boundary = format!("swanna-{}", laravel::str::random(24));

    let mut body = Vec::with_capacity(contents.len() + metadata.len() + 256);
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{metadata}\r\n").as_bytes(),
    );
    body.extend_from_slice(format!("--{boundary}\r\nContent-Type: {mime_type}\r\n\r\n").as_bytes());
    body.extend_from_slice(contents);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());

    (body, format!("multipart/related; boundary={boundary}"))
}
