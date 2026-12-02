use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use ts_rs::TS;

use crate::http::props::WorkspaceSummary;
use crate::models::{User, Workspace};

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct DashboardProps {
    pub workspaces: Vec<DashboardWorkspace>,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct DashboardWorkspace {
    #[serde(flatten)]
    pub workspace: WorkspaceSummary,
    #[ts(type = "number")]
    pub members_count: u64,
    #[ts(type = "number")]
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
            workspace: workspace.into(),
            members_count: workspace.members.count(),
            channels_count: workspace.channels.count(),
        })
        .collect();

    Ok(inertia::render("dashboard", DashboardProps { workspaces }))
}
