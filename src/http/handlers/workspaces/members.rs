use laravel::inertia::{self, Page, props};
use laravel::model::joined;
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::events::UnreadCountsChanged;
use crate::models::{Channel, Membership, Role, User, Workspace, WorkspacePolicy};
use crate::unread;

#[laravel::input]
#[validate(authorize(WorkspacePolicy::add_member, route("workspace")))]
pub struct NewMember {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn index(user: Authenticated<User>, mut workspace: Workspace) -> laravel::Result<Page> {
    user.authorize(WorkspacePolicy::view, &workspace).await?;

    workspace.load(Workspace::members).await?;
    let channels = workspace.channels().order_by(Channel::name).get().await?;
    let can_add_members = user.can(WorkspacePolicy::add_member, &workspace).await?;
    let changed = UnreadCountsChanged { user_id: user.id };
    let (reader, place) = (user.0.clone(), workspace.clone());
    let unread = inertia::lazy(async move || unread::counts(&reader, &place).await)
        .live(inertia::on(&changed)?)
        .throttle(2.seconds());

    Ok(inertia::render(
        "members/index",
        props! { workspace, channels, unread => unread, canAddMembers => can_add_members },
    ))
}

pub async fn store(workspace: Workspace, Valid(form): Valid<NewMember>) -> laravel::Result<Redirect> {
    let Some(member) = User::first_where(User::email.eq(&form.email)).await? else {
        tracing::debug!(email = %form.email, "No account to add as a member");
        invalid!(email => "No Converse account uses that email yet.");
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
