//! Handlers that only the end-to-end suite calls, registered when `APP_ENV` is `e2e`.

pub mod database;
pub mod mail;
pub mod messages;
pub mod sessions;
pub mod users;
pub mod workspaces;
