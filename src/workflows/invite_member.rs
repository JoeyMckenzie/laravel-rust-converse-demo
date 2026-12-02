use laravel::mail;
use laravel::prelude::*;
use laravel::queue::Queueable;
use laravel::workflow::{Run, Token, workflow};

use crate::mail::{InvitationEmail, InvitationReminderEmail};
use crate::models::Invitation;

/// Emails an invitation, waits three days for the invitee to accept, and sends one reminder if
/// they haven't. Expiring needs no step: the signed link and `expires_at` run out on their own.
#[derive(Queueable)]
pub struct InviteMember {
    pub invitation_id: i64,
}

/// Resumed with the ID of the user who accepted the invitation.
#[must_use]
pub fn acceptance(invitation_id: i64) -> Token<i64> {
    Token::new(format!("invitations.{invitation_id}.accepted"))
}

#[workflow(name = "invitations.invite_member")]
impl InviteMember {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("send invitation", self.send_invitation()).await?;

        let accepted = run.wait_for(acceptance(self.invitation_id)).timeout(3.days()).await?;

        if accepted.is_none() {
            run.step("send reminder", self.send_reminder()).await?;
        }

        Ok(())
    }
}

impl InviteMember {
    async fn send_invitation(&self) -> laravel::Result<()> {
        let invitation = self.invitation().await?;

        mail::to(&invitation.email)
            .send(InvitationEmail {
                inviter: invitation.inviter.name.clone(),
                workspace: invitation.workspace.name.clone(),
                url: invitation.url()?,
                expires: invitation.expires_in(),
            })
            .await?;
        tracing::info!(invitation.id = invitation.id, "Invitation sent");

        Ok(())
    }

    async fn send_reminder(&self) -> laravel::Result<()> {
        let invitation = self.invitation().await?;

        // The invitee may accept between the wait timing out and this step...
        if !invitation.is_pending() {
            tracing::debug!(
                invitation.id = invitation.id,
                "Invitation no longer pending, skipping reminder"
            );
            return Ok(());
        }

        mail::to(&invitation.email)
            .send(InvitationReminderEmail {
                inviter: invitation.inviter.name.clone(),
                workspace: invitation.workspace.name.clone(),
                url: invitation.url()?,
                expires: invitation.expires_in(),
            })
            .await?;
        tracing::info!(invitation.id = invitation.id, "Invitation reminder sent");

        Ok(())
    }

    async fn invitation(&self) -> laravel::Result<Invitation> {
        Invitation::query()
            .with(Invitation::workspace)
            .with(Invitation::inviter)
            .find_or_fail(self.invitation_id)
            .await
    }
}
