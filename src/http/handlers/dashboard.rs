use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{User, Workspace};

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let workspaces = user
        .workspaces()
        .query()
        .with_count(Workspace::members)
        .with_count(Workspace::channels)
        .order_by(Workspace::name)
        .get()
        .await?;

    Ok(inertia::render("dashboard", props! { workspaces }))
}
