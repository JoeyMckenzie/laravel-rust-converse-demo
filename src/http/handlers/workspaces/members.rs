use laravel::inertia::{self, Page, props};
use laravel::model::{create, joined};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{Channel, Invitation, Membership, Role, User, Workspace, WorkspacePolicy};
use crate::unread;
use crate::workflows::{InviteMember, acceptance};

#[laravel::input]
#[validate(authorize(WorkspacePolicy::add_member, route("workspace")))]
pub struct NewMember {
    #[transform(lowercase)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn index(user: Authenticated<User>, mut workspace: Workspace) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    workspace.load(Workspace::members).await?;
    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let can_add_members = user.can(WorkspacePolicy::add_member, &workspace).await?;
    let invitations = if can_add_members {
        workspace
            .invitations()
            .filter(Invitation::accepted_at.is_null() & Invitation::expires_at.is_future())
            .order_by(Invitation::id)
            .get()
            .await?
    } else {
        Vec::new()
    };
    let unread = unread::prop(&user, &workspace, None)?;

    Ok(inertia::render(
        "members/index",
        props! { workspace, channels, invitations, unread => unread, canAddMembers => can_add_members },
    ))
}

/// Adds someone who already has an account straight away, and invites anyone else by email.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    workspace: Workspace,
    Valid(form): Valid<NewMember>,
) -> laravel::Result<Redirect> {
    let Some(member) = User::first_where(User::email.eq(&form.email)).await? else {
        return invite(&user, &workspace, &form.email).await;
    };

    if workspace.has_member(&member).await? {
        invalid!(email => "They're already a member of this workspace.");
    }

    workspace
        .members()
        .attach((&member, joined!(Membership { role: Role::Member })))
        .await?;
    tracing::info!(member.id = member.id, "Member added");

    inertia::flash("toast", format!("Added {} to {}.", member.name, workspace.name))?;

    Ok(Redirect::back())
}

async fn invite(inviter: &User, workspace: &Workspace, email: &str) -> laravel::Result<Redirect> {
    let pending = workspace
        .invitations()
        .filter(Invitation::email.eq(email) & Invitation::accepted_at.is_null() & Invitation::expires_at.is_future())
        .exists()
        .await?;
    if pending {
        invalid!(email => "You've already invited them. Their invite is still pending.");
    }

    let invitation = create!(Invitation {
        workspace,
        inviter,
        email,
        expires_at: laravel::now().plus(7.days()).timestamp(),
    })
    .await?;

    InviteMember {
        invitation_id: invitation.id,
    }
    .start()
    .claim(acceptance(invitation.id))
    .attribute("workspace", &workspace.slug)
    .await?;
    tracing::info!(invitation.id = invitation.id, "Member invited");

    inertia::flash(
        "toast",
        format!("Invited {email} to {}. Their link works for 7 days.", workspace.name),
    )?;

    Ok(Redirect::back())
}
