use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::TryStreamExt;

use laravel::container::Inject;

use crate::services::announcements_archive::AnnouncementsArchive;

const MAX_PDF_BYTES: u64 = 64 * 1024 * 1024;

/// Upload announcements history kept locally (announcements/historia) to the archive.
#[command("announcements:archive-history")]
pub async fn archive_history(
    /// Delete each local file after it was uploaded successfully.
    #[arg(long)]
    delete: bool,
    archive: Inject<dyn AnnouncementsArchive>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let local = storage::disk("announcements")?;
    let paths: Vec<String> = local.files("historia").try_collect().await?;

    let mut failed = false;

    for path in paths {
        let name = path.rsplit('/').next().unwrap_or(&path).to_owned();

        if name.starts_with('.') {
            continue;
        }

        match upload(&*archive, &local, &path, &name).await {
            Ok(true) => console.line(format!("  copy  {name}")),
            Ok(false) => console.line(format!("  skip  {name} (exists)")),
            Err(error) => {
                console.error(format!("  FAIL  {name}: {error}"));
                failed = true;
                continue;
            }
        }

        if delete {
            local.delete(&path).await?;
        }
    }

    if failed {
        console.error("Finished with errors.");
        return Ok(1);
    }

    console.success("Done.");

    Ok(0)
}

/// Returns whether the file was uploaded, or `false` when the archive already had it.
async fn upload(
    archive: &dyn AnnouncementsArchive,
    local: &storage::Disk,
    path: &str,
    name: &str,
) -> laravel::Result<bool> {
    if archive.exists(name).await? {
        return Ok(false);
    }

    let contents = local.get_with_limit(path, MAX_PDF_BYTES).await?;

    archive.store(name, &contents).await?;

    Ok(true)
}
