use laravel::config::Section;

/// Who gets the "update the announcements" email from `/api/report-old`.
#[derive(Debug, Clone, Section)]
pub struct Reports {
    #[env("REPORT_OLD_RECIPIENT", default = "marcin.konopka98@protonmail.com")]
    pub recipient: String,
}

/// Where past announcements are archived: `local` (the `announcements_archive` disk, the default)
/// or `google` (Google Drive). Production should set `google`.
#[derive(Debug, Clone, Section)]
pub struct AnnouncementsArchiveConfig {
    #[env("ANNOUNCEMENTS_ARCHIVE", default = "local")]
    pub driver: String,
}

impl AnnouncementsArchiveConfig {
    pub fn uses_google_drive(&self) -> bool {
        self.driver.eq_ignore_ascii_case("google")
    }
}

/// Google Drive credentials for the announcements archive (see src/services/google_drive.rs).
#[derive(Debug, Clone, Section)]
pub struct GoogleDrive {
    #[env("GOOGLE_DRIVE_CLIENT_ID")]
    pub client_id: Option<String>,
    #[env("GOOGLE_DRIVE_CLIENT_SECRET")]
    pub client_secret: Option<String>,
    #[env("GOOGLE_DRIVE_REFRESH_TOKEN")]
    pub refresh_token: Option<String>,
    /// A shared drive to use instead of "My Drive".
    #[env("GOOGLE_DRIVE_TEAM_DRIVE_ID")]
    pub team_drive_id: Option<String>,
    #[env("GOOGLE_DRIVE_FOLDER", default = "swanna-cms")]
    pub folder: String,
}
