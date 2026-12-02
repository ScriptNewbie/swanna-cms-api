use laravel::config::Section;

/// Who gets the "update the announcements" email from `/api/report-old`.
#[derive(Debug, Clone, Section)]
pub struct Reports {
    #[env("REPORT_OLD_RECIPIENT", default = "marcin.konopka98@protonmail.com")]
    pub recipient: String,
}

/// Google Drive credentials for the announcements archive.
///
/// TODO(google-drive): unused until the `announcements_archive` disk is backed by Google Drive
/// again (see src/config/filesystems.rs). Kept so the deployment's env vars stay documented.
#[derive(Debug, Clone, Section)]
pub struct GoogleDrive {
    #[env("GOOGLE_DRIVE_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GOOGLE_DRIVE_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    #[env("GOOGLE_DRIVE_REFRESH_TOKEN")]
    pub refresh_token: Option<String>,
    #[env("GOOGLE_DRIVE_TEAM_DRIVE_ID")]
    pub team_drive_id: Option<String>,
    #[env("GOOGLE_DRIVE_FOLDER", default = "swanna-cms")]
    pub folder: String,
}
