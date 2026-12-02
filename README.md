## About

Simple CMS for [swanna.net.pl](https://swanna.net.pl), built with [Laravel for Rust](https://laravel.com/rust) and React (Inertia.js). It started as my first Laravel (PHP) project, created mainly to get familiar with the framework and to replace an old, legacy CMS, and was later rewritten to Laravel for Rust.

Feel free to contribute.

## Project structure

- `src/app.rs` – application setup: migrations, auth guard, routes, middleware.
- `src/routes/` – `web.rs` (admin panel, Inertia) and `api.rs` (public API under `/api`).
- `src/http/handlers/` – request handlers, `src/http/middleware/` – admin checks and Inertia shared props.
- `src/http/guards.rs` – bearer-token auth that reads Laravel Sanctum's `personal_access_tokens`.
- `src/models/` – database models.
- `src/config/` – database, storage disks and service settings.
- `src/console/` – console commands (`announcements:archive-history`).
- `src/services/` – the announcements archive (`Inject<dyn AnnouncementsArchive>`) and the small Google Drive client behind it. Laravel Rust has no custom storage drivers, so the archive isn't a disk; `ANNOUNCEMENTS_ARCHIVE` picks `local` (`storage/app/announcements_archive`, the default) or `google`; production must set `google`.
- `database/migrations/` – migrations. The first nine keep the PHP app's file names so an existing database sees them as already run.
- `resources/js/` – React frontend (Inertia v3). Ziggy is replaced by the small `resources/js/route.ts` helper.
- `resources/views/` – the Inertia root view and the server-rendered `/old` and `/privacy` pages (MiniJinja).

## Development

Requires Rust 1.99+, Node.js 22+, PostgreSQL and the [Laravel CLI](https://laravel.com/rust/docs/installation).

```sh
cp .env.example .env    # then set DATABASE_URL
laravel key:generate
npm install
laravel migrate
cargo run               # http://127.0.0.1:8000
npm run dev             # in another terminal
```

`cargo clippy --all-targets` lints the Rust code and `npm run types:check` typechecks the frontend.

## Deployment

The `Dockerfile` builds a release binary and the frontend assets into a small Debian image that listens on port 80. On start the entrypoint runs `migrate --force` (set `RUN_MIGRATIONS=false` to skip) and then the server. Keep `storage/app` on a persistent volume.

Environment changes compared to the PHP app:

- `DATABASE_URL` (such as `postgres://user:pass@host:5432/db`) replaces `DB_HOST`, `DB_PORT`, `DB_DATABASE`, `DB_USERNAME` and `DB_PASSWORD`. `DB_CONNECTION` is `postgres`.
- `CACHE_STORE=memory` and `QUEUE_CONNECTION=sync` (the image sets both). The `cache`, `jobs`, `failed_jobs`, `job_batches` and `password_reset_tokens` tables are dropped by a migration.
- Set `MAIL_MAILER=lettre` to keep sending over SMTP with the existing `MAIL_HOST`, `MAIL_PORT`, `MAIL_USERNAME`, `MAIL_PASSWORD` and `MAIL_ENCRYPTION` variables.
- Set `ANNOUNCEMENTS_ARCHIVE=google` (plus the existing `GOOGLE_DRIVE_*` variables). Without it, archived announcements go to `storage/app/announcements_archive`.
- The `sessions` table is recreated with the Laravel Rust schema, so everyone is logged out once after the first deploy.

## Rewrite notes and TODOs

Search the code for `TODO(` to find these:

- `TODO(mail)`: SMTP goes through a custom `lettre` mailer (`src/support/lettre_transport.rs`) because Laravel Rust has no SMTP transport yet. It's named `lettre`, not `smtp`, so if an official one ships, switch `MAIL_MAILER` to it and delete the module and its registration in `src/app.rs`.
- `TODO(auth)`: `/api/user` accepts Sanctum bearer tokens only (no session cookie, no abilities, no `last_used_at` updates). The email verification and password confirmation routes were dropped.
- `TODO(cache)`: the in-memory cache is per process (login throttling, password reset tokens).
- `TODO(deploy)`: every proxy is trusted for `X-Forwarded-*` (needed for https URLs behind the reverse proxy); narrow it to the proxy address in `src/app.rs`.
