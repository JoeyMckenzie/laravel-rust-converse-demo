use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::url;

use crate::http::handlers::invitations;
use crate::models::{User, Workspace};

/// An email address a workspace owner invited. The invitee accepts through a signed link that stops
/// working at `expires_at`.
#[model]
pub struct Invitation {
    pub id: i64,
    pub workspace_id: i64,
    pub inviter_id: i64,
    pub email: String,
    pub expires_at: Timestamp,
    pub accepted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workspace: BelongsTo<Workspace>,
    #[belongs_to(foreign_key = "inviter_id")]
    pub inviter: BelongsTo<User>,
}

impl Invitation {
    #[must_use]
    pub fn is_pending(&self) -> bool {
        self.accepted_at.is_none() && self.expires_at.is_future()
    }

    /// When the link stops working, for emails. Whole days round up, so a fresh invite reads
    /// "in 7 days" rather than `for_humans`'s "in 6 days"...
    #[must_use]
    pub fn expires_in(&self) -> String {
        let hours = laravel::now().timestamp().diff_in_hours(&self.expires_at);

        match (hours + 23) / 24 {
            ..=1 => "in 1 day".to_owned(),
            days => format!("in {days} days"),
        }
    }

    /// The signed link the invitee opens, which expires with the invitation.
    pub fn url(&self) -> laravel::Result<String> {
        url::temporary_signed_route(invitations::show, self.expires_at, self)
    }
}

pub struct InvitationPolicy;

#[policy]
impl InvitationPolicy {
    #[must_use]
    pub fn accept(user: &User, invitation: &Invitation) -> Access {
        if user.email.eq_ignore_ascii_case(&invitation.email) {
            Access::allow()
        } else {
            Access::deny(format!(
                "This invite is for {}. Log in with that address to accept it.",
                invitation.email
            ))
        }
    }
}

#[factory(Invitation)]
pub struct InvitationFactory;

impl InvitationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Invitation> {
        create!(Invitation {
            workspace: Workspace::factory(),
            inviter: User::factory(),
            email: fake.unique().email(),
            expires_at: laravel::now().plus(7.days()).timestamp(),
        })
    }
}
