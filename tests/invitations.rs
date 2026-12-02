use app::http::handlers::invitations::acceptance;
use app::mail::{InvitationEmail, InvitationReminderEmail};
use app::models::{Invitation, User, Workspace};
use app::workflows::{self, InviteMember};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::url;
use laravel::workflow;

struct Invited {
    owner: User,
    workspace: Workspace,
    invitation: Invitation,
}

async fn invited(email: &str) -> laravel::Result<Invited> {
    let owner = create!(User::factory() { name: "Olive Owner" }).await?;
    let workspace = create!(Workspace::factory().owned_by(&owner) { name: "Acme" }).await?;
    let invitation = create!(Invitation::factory() {
        workspace: &workspace,
        inviter: &owner,
        email,
    })
    .await?;

    Ok(Invited {
        owner,
        workspace,
        invitation,
    })
}

fn acceptance_url(invitation: &Invitation) -> laravel::Result<String> {
    url::temporary_signed_route(acceptance::store, invitation.expires_at, invitation)
}

#[laravel::test]
async fn owners_invite_addresses_without_an_account_and_see_them_pending(app: Application) -> laravel::Result<()> {
    let workflows = workflow::fake();
    let owner = create!(User::factory() { name: "Olive Owner" }).await?;
    let teammate = User::factory().create().await?;
    let workspace = create!(Workspace::factory().owned_by(&owner).with_members(std::slice::from_ref(&teammate)) {
        name: "Acme"
    })
    .await?;
    let members = format!("/workspaces/{}/members", workspace.slug);

    app.post(&members)
        .acting_as(&owner)
        .form([("email", "Ada@Example.com")])
        .await
        .assert_redirect();

    let invitation = Invitation::first_where(Invitation::email.eq("ada@example.com"))
        .await?
        .expect("invitation");
    assert_eq!(invitation.workspace_id, workspace.id);
    workflows.assert_started_where::<InviteMember>(|run| run.invitation_id == invitation.id);

    app.get(&members)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("invitations", 1)
        .equals("invitations.0.email", "ada@example.com");
    app.get(&members)
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .has_count("invitations", 0);

    app.post(&members)
        .acting_as(&owner)
        .form([("email", "ada@example.com")])
        .await
        .assert_invalid(&["email"]);
    app.post(&members)
        .acting_as(&teammate)
        .form([("email", "grace@example.com")])
        .await
        .assert_status(403);
    workflows.assert_started_times::<InviteMember>(1);

    Ok(())
}

#[laravel::test]
async fn the_workflow_sends_one_reminder_after_three_days_without_an_answer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let Invited { invitation, .. } = invited("ada@example.com").await?;

    let run = app
        .workflow(InviteMember {
            invitation_id: invitation.id,
        })
        .await;

    mail.assert_sent_where::<InvitationEmail>(|sent| {
        sent.has_to("ada@example.com")
            && sent.subject() == "Olive Owner invited you to Acme on Converse"
            && sent
                .text()
                .is_some_and(|text| text.contains(&format!("/invitations/{}?", invitation.id)))
    });
    run.assert_waiting_for(workflows::acceptance(invitation.id));

    app.travel(2.days());
    run.advance().await;
    mail.assert_not_sent::<InvitationReminderEmail>();

    app.travel(1.days().hours(1));
    run.advance().await.assert_completed();
    mail.assert_sent_where::<InvitationReminderEmail>(|sent| {
        sent.has_to("ada@example.com") && sent.text().is_some_and(|text| text.contains("expires in 4 days"))
    });
    mail.assert_sent_times::<InvitationReminderEmail>(1);

    Ok(())
}

#[laravel::test]
async fn accepting_ends_the_workflow_without_a_reminder(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let Invited { invitation, .. } = invited("ada@example.com").await?;

    let run = app
        .workflow(InviteMember {
            invitation_id: invitation.id,
        })
        .await;
    run.resume(workflows::acceptance(invitation.id), 1)
        .await
        .assert_step_not_ran("send reminder")
        .assert_completed();

    mail.assert_not_sent::<InvitationReminderEmail>();

    Ok(())
}

#[laravel::test]
async fn invitees_who_sign_up_with_the_invited_address_join_and_are_verified(app: Application) -> laravel::Result<()> {
    let Invited {
        workspace, invitation, ..
    } = invited("ada@example.com").await?;
    let ada = create!(User::factory().unverified() { email: "ada@example.com" }).await?;
    let grace = User::factory().create().await?;

    app.get(invitation.url()?).await.assert_redirect_to("/login");
    app.get(invitation.url()?)
        .acting_as(&ada)
        .await
        .assert_inertia()
        .component("invitations/show")
        .equals("canAccept", true)
        .equals("expired", false)
        .equals("invitation.workspace.name", "Acme");

    app.get(invitation.url()?)
        .acting_as(&grace)
        .await
        .assert_inertia()
        .equals("canAccept", false);
    app.post(acceptance_url(&invitation)?)
        .acting_as(&grace)
        .await
        .assert_status(403);
    app.post(format!("/invitations/{}/acceptance", invitation.id))
        .acting_as(&ada)
        .await
        .assert_status(403);
    assert!(!workspace.has_member(&grace).await?);
    assert!(!workspace.has_member(&ada).await?);

    app.post(acceptance_url(&invitation)?)
        .acting_as(&ada)
        .await
        .assert_redirect_to(format!("/workspaces/{}", workspace.slug));

    assert!(workspace.has_member(&ada).await?);
    assert!(User::find_or_fail(ada.id).await?.email_verified_at.is_some());
    assert!(Invitation::find_or_fail(invitation.id).await?.accepted_at.is_some());
    app.get(invitation.url()?)
        .acting_as(&ada)
        .await
        .assert_redirect_to(format!("/workspaces/{}", workspace.slug));

    Ok(())
}

#[laravel::test]
async fn expired_invites_say_so_and_cannot_be_accepted(app: Application) -> laravel::Result<()> {
    let Invited {
        owner,
        workspace,
        invitation,
    } = invited("ada@example.com").await?;
    let ada = create!(User::factory() { email: "ada@example.com" }).await?;
    let (link, accept) = (invitation.url()?, acceptance_url(&invitation)?);

    app.travel(7.days().minutes(1));

    app.get(&link)
        .acting_as(&ada)
        .await
        .assert_inertia()
        .equals("expired", true)
        .equals("canAccept", false);
    app.post(&accept).acting_as(&ada).await.assert_status(403);
    assert!(!workspace.has_member(&ada).await?);

    app.get(format!("/workspaces/{}/members", workspace.slug))
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("invitations", 0);

    Ok(())
}
