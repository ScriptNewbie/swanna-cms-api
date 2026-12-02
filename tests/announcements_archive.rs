use app::services::announcements_archive::AnnouncementsArchive;
use laravel::http::Method;
use laravel::http::client::{self, Request};
use laravel::storage;
use laravel::testing::prelude::*;

const TOKEN: &str = "oauth2.googleapis.com/token";
const UPLOAD: &str = "googleapis.com/upload/drive/v3/files";
const FILES: &str = "googleapis.com/drive/v3/files";
// Fake patterns match the whole URL, so the query string needs a wildcard...
const UPLOAD_ANY: &str = "googleapis.com/upload/drive/v3/files*";
const FILES_ANY: &str = "googleapis.com/drive/v3/files*";

/// Neither archive test needs the database, and every Google setting is pinned so a local `.env`
/// can't leak real credentials into them.
fn app_with(driver: &str) -> Application {
    app::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("CACHE_STORE", "memory"),
            ("ANNOUNCEMENTS_ARCHIVE", driver),
            ("GOOGLE_DRIVE_CLIENT_ID", "client-id"),
            ("GOOGLE_DRIVE_CLIENT_SECRET", "client-secret"),
            ("GOOGLE_DRIVE_REFRESH_TOKEN", "refresh-token"),
            ("GOOGLE_DRIVE_TEAM_DRIVE_ID", ""),
            ("GOOGLE_DRIVE_FOLDER", "swanna-cms"),
        ])
        .create()
}

fn google_drive() -> Application {
    app_with("google")
}

fn local() -> Application {
    app_with("local")
}

async fn archive() -> laravel::Result<Inject<dyn AnnouncementsArchive>> {
    laravel::resolve::<dyn AnnouncementsArchive>().await
}

/// Folder lookups answer with an ID per folder name, as if both folders already exist...
fn existing_folders(request: &Request) -> serde_json::Value {
    let url = request.url();

    if url.contains("ogloszenia") {
        json!({ "files": [{ "id": "archive-folder" }] })
    } else if url.contains("swanna-cms") {
        json!({ "files": [{ "id": "root-folder" }] })
    } else {
        json!({ "files": [] })
    }
}

#[laravel::test(app = google_drive)]
async fn uploads_announcements_into_the_archive_folder() -> laravel::Result<()> {
    let http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(UPLOAD_ANY, json!({ "id": "uploaded" }))
        .with(FILES_ANY, existing_folders);

    archive().await?.store("01-12-2026-abcde.pdf", b"%PDF-1.4 test").await?;

    http.assert_sent(|request| request.url().contains(TOKEN) && request.data()["refresh_token"] == "refresh-token");
    http.assert_sent(|request| {
        let body = String::from_utf8_lossy(request.body());

        request.method() == Method::POST
            && request.url().contains(UPLOAD)
            && request.url().contains("uploadType=multipart")
            && request.has_header("authorization", "Bearer access-token")
            && request
                .header("content-type")
                .is_some_and(|value| value.starts_with("multipart/related"))
            && body.contains(r#""name":"01-12-2026-abcde.pdf""#)
            && body.contains(r#""parents":["archive-folder"]"#)
            && body.contains("%PDF-1.4 test")
    });
    http.assert_not_sent(|request| {
        request.method() == Method::POST && request.url().contains(FILES) && !request.url().contains(UPLOAD)
    });

    Ok(())
}

#[laravel::test(app = google_drive)]
async fn creates_missing_folders_before_uploading() -> laravel::Result<()> {
    let http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(UPLOAD_ANY, json!({ "id": "uploaded" }))
        .with(FILES_ANY, |request: &Request| {
            if request.method() == Method::POST {
                let name = request.data()["name"].as_str().unwrap_or_default().to_owned();
                json!({ "id": format!("{name}-id") })
            } else {
                json!({ "files": [] })
            }
        });

    archive().await?.store("archived.pdf", b"%PDF").await?;

    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.data()["name"] == "swanna-cms"
            && request.data()["parents"][0] == "root"
            && request.data()["mimeType"] == "application/vnd.google-apps.folder"
    });
    http.assert_sent(|request| {
        request.method() == Method::POST
            && request.data()["name"] == "ogloszenia"
            && request.data()["parents"][0] == "swanna-cms-id"
    });
    http.assert_sent(|request| {
        request.url().contains(UPLOAD)
            && String::from_utf8_lossy(request.body()).contains(r#""parents":["ogloszenia-id"]"#)
    });

    Ok(())
}

#[laravel::test(app = google_drive)]
async fn checks_whether_a_file_is_already_archived() -> laravel::Result<()> {
    let _http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(FILES_ANY, |request: &Request| {
            let url = request.url();

            if url.contains("present.pdf") {
                json!({ "files": [{ "id": "file" }] })
            } else if url.contains("missing.pdf") {
                json!({ "files": [] })
            } else {
                existing_folders(request)
            }
        });

    let archive = archive().await?;

    assert!(archive.exists("present.pdf").await?);
    assert!(!archive.exists("missing.pdf").await?);

    Ok(())
}

#[laravel::test(app = google_drive)]
async fn a_missing_archive_folder_means_the_file_is_not_archived() -> laravel::Result<()> {
    let http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(FILES_ANY, json!({ "files": [] }));

    assert!(!archive().await?.exists("anything.pdf").await?);

    http.assert_not_sent(|request| request.method() == Method::POST && !request.url().contains(TOKEN));

    Ok(())
}

#[laravel::test(app = google_drive)]
async fn reuses_the_access_token_until_it_expires() -> laravel::Result<()> {
    let http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(UPLOAD_ANY, json!({ "id": "uploaded" }))
        .with(FILES_ANY, existing_folders);

    let archive = archive().await?;
    archive.store("first.pdf", b"%PDF").await?;
    archive.store("second.pdf", b"%PDF").await?;

    let token_requests = http
        .recorded()
        .iter()
        .filter(|(request, _)| request.url().contains(TOKEN))
        .count();
    assert_eq!(token_requests, 1);

    Ok(())
}

#[laravel::test(app = google_drive)]
async fn a_failed_upload_is_an_error() -> laravel::Result<()> {
    let _http = client::fake()
        .with(TOKEN, json!({ "access_token": "access-token", "expires_in": 3600 }))
        .with(UPLOAD_ANY, 500)
        .with(FILES_ANY, existing_folders);

    assert!(archive().await?.store("archived.pdf", b"%PDF").await.is_err());

    Ok(())
}

#[laravel::test(app = local)]
async fn the_local_archive_writes_to_the_archive_disk() -> laravel::Result<()> {
    let http = client::fake();
    let disk = storage::fake("announcements_archive")?;

    let archive = archive().await?;
    archive.store("archived.pdf", b"%PDF").await?;

    disk.assert_contents("archived.pdf", b"%PDF").await;
    assert!(archive.exists("archived.pdf").await?);
    http.assert_nothing_sent();

    Ok(())
}
