pub mod channels;
pub mod members;

use laravel::db;
use laravel::inertia::{self, Page};
use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::str;
use ts_rs::TS;

use crate::models::{Channel, Membership, Role, User, Workspace, WorkspacePolicy};

#[laravel::input]
#[derive(TS)]
#[ts(export, export_to = "generated.ts")]
#[validate(authenticated)]
pub struct NewWorkspace {
    #[validate(required, max_length(80))]
    name: String,
}

pub async fn create() -> Page {
    inertia::render("workspaces/create", ())
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewWorkspace>,
) -> laravel::Result<Redirect> {
    let slug = available_slug(&form.name).await?;

    let workspace = db::transaction(async |_| {
        let workspace = create!(Workspace {
            name: &form.name,
            slug,
            owner: &user,
            channels: [Channel {
                name: "general",
                topic: "Announcements and anything everyone should see"
            }],
        })
        .await?;

        workspace
            .members()
            .attach((&user, joined!(Membership { role: Role::Owner })))
            .await?;

        Ok(workspace)
    })
    .await?;

    tracing::info!(workspace.id = workspace.id, workspace.slug = %workspace.slug, "Workspace created");

    Ok(redirect!(show, &workspace))
}

pub async fn show(user: Authenticated<User>, workspace: Workspace) -> laravel::Result<Redirect> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    let channel = workspace.channels().order_by(Channel::id).first_or_fail().await?;

    Ok(redirect!(channels::show, &workspace, &channel))
}

async fn available_slug(name: &str) -> laravel::Result<String> {
    let base = match name.slug() {
        slug if slug.is_empty() => "workspace".to_owned(),
        slug => slug,
    };

    if !Workspace::query().filter(Workspace::slug.eq(&base)).exists().await? {
        return Ok(base);
    }

    let slug = format!("{base}-{}", str::random(6).to_lowercase());
    tracing::debug!(taken = %base, %slug, "Workspace slug taken, adding a suffix");

    Ok(slug)
}
