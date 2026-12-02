use laravel::config::filesystems::{Filesystems, LocalDisk};
use laravel::config::{self, Env};

#[config::section]
fn filesystems(env: &Env) -> Filesystems {
    let mut filesystems = Filesystems::from_env(env);

    filesystems.add_disk("files", LocalDisk::new("storage/app/files"));
    filesystems.add_disk("announcements", LocalDisk::new("storage/app/announcements"));

    // The archive goes to Google Drive (src/services/announcements_archive.rs); this disk only
    // stands in for it when ANNOUNCEMENTS_ARCHIVE=local...
    filesystems.add_disk(
        "announcements_archive",
        LocalDisk::new("storage/app/announcements_archive"),
    );

    filesystems
}
