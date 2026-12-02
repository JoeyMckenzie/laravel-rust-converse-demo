use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::e2e;

/// Test fixtures for the Playwright suite. `src/app.rs` registers them only when `APP_ENV` is `e2e`.
pub fn routes(route: &mut Router) {
    route
        .prefix("/e2e")
        .without_middleware::<PreventRequestForgery>()
        .group(|route| {
            route.post("/database", e2e::database::store);
            route.post("/users", e2e::users::store);
            route.post("/workspaces", e2e::workspaces::store);
            route.post("/messages", e2e::messages::store);
            route.post("/sessions", e2e::sessions::store);
            route.get("/mail", e2e::mail::show);
        });
}
