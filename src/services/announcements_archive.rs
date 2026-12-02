use std::sync::Arc;

use async_trait::async_trait;
use laravel::container::Container;
use laravel::storage;

use crate::config::services::{AnnouncementsArchiveConfig, GoogleDrive as GoogleDriveConfig};
use crate::services::google_drive::GoogleDrive;

/// Where past announcements are kept. Handlers and commands take
/// `Inject<dyn AnnouncementsArchive>`; `ANNOUNCEMENTS_ARCHIVE` picks the implementation.
#[async_trait]
pub trait AnnouncementsArchive: Send + Sync {
    async fn exists(&self, name: &str) -> laravel::Result<bool>;

    async fn store(&self, name: &str, contents: &[u8]) -> laravel::Result<()>;
}

/// Builds the archive registered in src/app.rs.
pub async fn resolve(app: Container) -> laravel::Result<Arc<dyn AnnouncementsArchive>> {
    let config = app.config();

    if !config.section::<AnnouncementsArchiveConfig>().uses_google_drive() {
        return Ok(Arc::new(LocalArchive));
    }

    let drive = config.section::<GoogleDriveConfig>();

    Ok(Arc::new(GoogleDriveArchive {
        folder: format!("{}/ogloszenia", drive.folder.trim_matches('/')),
        drive: GoogleDrive::new(drive.clone()),
    }))
}

/// The PHP app's archive: `${GOOGLE_DRIVE_FOLDER}/ogloszenia` on Google Drive.
pub struct GoogleDriveArchive {
    drive: GoogleDrive,
    folder: String,
}

#[async_trait]
impl AnnouncementsArchive for GoogleDriveArchive {
    async fn exists(&self, name: &str) -> laravel::Result<bool> {
        self.drive.exists(&self.folder, name).await
    }

    async fn store(&self, name: &str, contents: &[u8]) -> laravel::Result<()> {
        self.drive.put(&self.folder, name, contents, "application/pdf").await
    }
}

/// The `announcements_archive` disk, for development without Google credentials.
pub struct LocalArchive;

const LOCAL_DISK: &str = "announcements_archive";

#[async_trait]
impl AnnouncementsArchive for LocalArchive {
    async fn exists(&self, name: &str) -> laravel::Result<bool> {
        storage::disk(LOCAL_DISK)?.exists(name).await
    }

    async fn store(&self, name: &str, contents: &[u8]) -> laravel::Result<()> {
        storage::disk(LOCAL_DISK)?.put(name, contents).await
    }
}
