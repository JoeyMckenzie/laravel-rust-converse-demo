pub mod acceptance;

use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::{self, InvalidSignature};

use crate::http::handlers::workspaces;
use crate::models::{Invitation, InvitationPolicy, User, Workspace};

/// The page an invite link opens. An expired link still shows the invitation, so the invitee
/// knows to ask for a new one; a tampered link gets the usual `403`.
pub async fn show(
    user: Authenticated<User>,
    mut invitation: Invitation,
    request: Request,
) -> laravel::Result<Response> {
    let expired = match request.validate_signature(&[]) {
        Ok(()) => false,
        Err(InvalidSignature::Expired) => true,
        Err(error) => return Err(error.into()),
    };

    if invitation.accepted_at.is_some() {
        let workspace = Workspace::find_or_fail(invitation.workspace_id).await?;
        return Ok(redirect!(workspaces::show, &workspace).into_response());
    }

    invitation.load(Invitation::workspace).await?;
    invitation.load(Invitation::inviter).await?;
    let can_accept = !expired && user.can(InvitationPolicy::accept, &invitation).await?;
    let accept_url = url::temporary_signed_route(acceptance::store, invitation.expires_at, &invitation)?;

    Ok(inertia::render(
        "invitations/show",
        props! { invitation, expired, canAccept => can_accept, acceptUrl => accept_url },
    )
    .into_response())
}
