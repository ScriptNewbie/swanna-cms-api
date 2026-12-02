use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::str;
use laravel::validation::invalid;

use crate::models::CustomButtonSetting;
use crate::services::announcements_archive::AnnouncementsArchive;

const DISK: &str = "announcements";
const CURRENT_FILE: &str = "ogloszenia.pdf";
const NEXT_FILE: &str = "next.pdf";
/// Uploads are capped at 35 MB (see src/app.rs)...
const MAX_PDF_BYTES: u64 = 35 * 1024 * 1024;

#[laravel::input]
#[validate(authenticated)]
pub struct NewAnnouncements {
    #[validate(required, file, mimes("pdf"))]
    file: UploadedFile,
}

pub async fn index() -> laravel::Result<Page> {
    let next_available = storage::disk(DISK)?.exists(NEXT_FILE).await?;
    let custom_button_settings = CustomButtonSetting::current().await?;

    Ok(inertia::render(
        "Announcements/Index",
        props! {
            nextAvailable => next_available,
            customButtonSettings => custom_button_settings,
        },
    ))
}

/// Replaces this week's announcements, archiving the previous ones first.
pub async fn store(
    archive: Inject<dyn AnnouncementsArchive>,
    Valid(form): Valid<NewAnnouncements>,
) -> laravel::Result<Redirect> {
    archive_current(&*archive).await?;

    form.file.store_as("", CURRENT_FILE).disk(DISK).await?;

    Ok(Redirect::back())
}

pub async fn store_next(Valid(form): Valid<NewAnnouncements>) -> laravel::Result<Redirect> {
    form.file.store_as("", NEXT_FILE).disk(DISK).await?;

    Ok(Redirect::back())
}

/// Makes next week's announcements the current ones.
pub async fn promote_next(archive: Inject<dyn AnnouncementsArchive>) -> laravel::Result<Redirect> {
    let disk = storage::disk(DISK)?;

    if !disk.exists(NEXT_FILE).await? {
        invalid!(next => "Nie ma jeszcze ogłoszeń z następnego tygodnia!");
    }

    archive_current(&*archive).await?;

    disk.move_to(NEXT_FILE, CURRENT_FILE).await?;

    Ok(Redirect::back())
}

/// Public PDF used by the website and the mobile app (`/api/ogloszenia/{filename}`).
pub async fn show(Params(filename): Params<String>) -> laravel::Result<Response> {
    if filename != CURRENT_FILE && filename != NEXT_FILE {
        return Err(laravel::abort(404));
    }

    Ok(storage::disk(DISK)?.response(&filename)?.with_headers([
        ("content-type", "application/pdf"),
        ("cache-control", "no-cache, no-store, must-revalidate, max-age=0"),
        ("pragma", "no-cache"),
        ("expires", "0"),
    ]))
}

/// Uploads the current announcements to the archive and only then removes them, so a failed
/// upload leaves them untouched and the caller gets a validation error instead.
async fn archive_current(archive: &dyn AnnouncementsArchive) -> laravel::Result<()> {
    let local = storage::disk(DISK)?;

    if !local.exists(CURRENT_FILE).await? {
        return Ok(());
    }

    let archived_name = format!("{}-{}.pdf", laravel::now().strftime("%d-%m-%Y"), str::random(5));
    let contents = local.get_with_limit(CURRENT_FILE, MAX_PDF_BYTES).await?;

    if let Err(error) = archive.store(&archived_name, &contents).await {
        tracing::error!(file = archived_name, %error, "Archiving announcements failed");

        invalid!(archive => "Nie udało się zarchiwizować obecnych ogłoszeń na Google Drive. Ogłoszenia nie zostały zmienione, spróbuj ponownie później.");
    }

    local.delete(CURRENT_FILE).await?;

    Ok(())
}
