use laravel::db;
use laravel::inertia;
use laravel::model::{joined, update};
use laravel::prelude::*;
use laravel::workflow;

use crate::http::handlers::workspaces;
use crate::models::{Invitation, InvitationPolicy, Membership, Role, User, Workspace};
use crate::workflows::acceptance;

/// Joins the invitee to the workspace. The link was emailed to their address, so it also verifies
/// that address if they signed up just to accept.
pub async fn store(Authenticated(user): Authenticated<User>, mut invitation: Invitation) -> laravel::Result<Redirect> {
    user.authorize(InvitationPolicy::accept, &invitation).await?;

    let workspace = Workspace::find_or_fail(invitation.workspace_id).await?;
    if invitation.accepted_at.is_some() {
        return Ok(redirect!(workspaces::show, &workspace));
    }

    db::transaction(async |_| {
        if !workspace.has_member(&user).await? {
            workspace
                .members()
                .attach((&user, joined!(Membership { role: Role::Member })))
                .await?;
        }

        update!(invitation {
            accepted_at: laravel::now()
        })
        .await?;

        if user.email_verified_at.is_none() {
            let mut user = user.clone();
            update!(user {
                email_verified_at: laravel::now()
            })
            .await?;
        }

        workflow::resume(acceptance(invitation.id), user.id).await?;

        Ok(())
    })
    .await?;
    tracing::info!(invitation.id = invitation.id, "Invitation accepted");

    inertia::flash("toast", format!("Welcome to {}.", workspace.name))?;

    Ok(redirect!(workspaces::show, &workspace))
}
