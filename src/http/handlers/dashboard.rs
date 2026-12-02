use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use typeshare::typeshare;

use crate::http::props::Id;
use crate::models::{User, Workspace};

#[typeshare]
#[derive(Serialize)]
pub struct DashboardProps {
    pub workspaces: Vec<DashboardWorkspace>,
}

#[typeshare]
#[derive(Serialize)]
pub struct DashboardWorkspace {
    pub id: Id,
    pub name: String,
    pub slug: String,
    #[typeshare(serialized_as = "I54")]
    pub members_count: u64,
    #[typeshare(serialized_as = "I54")]
    pub channels_count: u64,
}

#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let workspaces = user
        .workspaces()
        .query()
        .with_count(Workspace::members)
        .with_count(Workspace::channels)
        .order_by(Workspace::name)
        .get()
        .await?
        .iter()
        .map(|workspace| DashboardWorkspace {
            id: workspace.id,
            name: workspace.name.clone(),
            slug: workspace.slug.clone(),
            members_count: workspace.members.count(),
            channels_count: workspace.channels.count(),
        })
        .collect();

    Ok(inertia::render("dashboard", DashboardProps { workspaces }))
}
