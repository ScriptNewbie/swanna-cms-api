use std::path::Path;

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::stream::TryStreamExt;

const DISK: &str = "files";

#[laravel::input]
#[validate(authenticated)]
pub struct NewFile {
    #[validate(required, file)]
    file: UploadedFile,
}

pub async fn index() -> laravel::Result<Page> {
    let files: Vec<String> = storage::disk(DISK)?.files("").try_collect().await?;
    let files: Vec<String> = files.iter().map(|path| file_name(path).to_owned()).collect();

    Ok(inertia::render("Files/Index", props! { files }))
}

pub async fn store(Valid(form): Valid<NewFile>) -> laravel::Result<Redirect> {
    // Files keep the name they were uploaded with because links in news posts point at it...
    let name = file_name(form.file.client_name()).to_owned();

    form.file.store_as("", name).disk(DISK).await?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(name): Params<String>) -> laravel::Result<Redirect> {
    storage::disk(DISK)?.delete(&name).await?;

    Ok(Redirect::back())
}

/// Public download used by links in news posts (`/api/files/{name}`).
pub async fn show(Params(name): Params<String>) -> laravel::Result<FileResponse> {
    storage::disk(DISK)?.response(&name)
}

fn file_name(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or(path)
}
