use laravel::console::{Console, command};
use laravel::storage;
use laravel::stream::TryStreamExt;

/// Upload announcements history kept locally (announcements/historia) to the archive disk.
///
/// TODO(google-drive): the archive disk is a local directory until Google Drive is supported
/// (see src/config/filesystems.rs), so this command only copies between local folders for now.
#[command("announcements:archive-history")]
pub async fn archive_history(
    /// Delete each local file after it was uploaded successfully.
    #[arg(long)]
    delete: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    let local = storage::disk("announcements")?;
    let archive = storage::disk("announcements_archive")?;
    let paths: Vec<String> = local.files("historia").try_collect().await?;

    let mut failed = false;

    for path in paths {
        let name = path.rsplit('/').next().unwrap_or(&path).to_owned();

        if name.starts_with('.') {
            continue;
        }

        if archive.exists(&name).await? {
            console.line(format!("  skip  {name} (exists)"));
        } else if let Err(error) = local.copy_to_disk_as(&archive, &path, &name).await {
            console.error(format!("  FAIL  {name}: {error}"));
            failed = true;
            continue;
        } else {
            console.line(format!("  copy  {name}"));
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
