use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk("files", LocalDisk::new("storage/app/files"));
    filesystems.add_disk("announcements", LocalDisk::new("storage/app/announcements"));

    // TODO(google-drive): Laravel Rust has no Google Drive driver yet, so archived announcements
    // go to a local directory for now. The PHP app archived to Google Drive under
    // "${GOOGLE_DRIVE_FOLDER:-swanna-cms}/ogloszenia" (see `GoogleDrive` in src/config/services.rs).
    // Once a Drive driver (or custom storage driver support) exists, register it here under the
    // same disk name — callers only ever use `storage::disk("announcements_archive")`.
    filesystems.add_disk(
        "announcements_archive",
        LocalDisk::new("storage/app/announcements_archive"),
    );

    filesystems
}
