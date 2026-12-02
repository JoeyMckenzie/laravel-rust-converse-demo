use app::jobs::SendUnreadDigests;
use app::models::{Channel, Membership, Message, Role, User, Workspace};
use app::notifications::{Mentioned, UnreadDigest};
use laravel::model::{create, joined};
use laravel::notification;
use laravel::testing::prelude::*;

struct Team {
    owner: User,
    teammate: User,
    workspace: Workspace,
    general: Channel,
    random: Channel,
}

async fn team() -> laravel::Result<Team> {
    let owner = create!(User::factory() { name: "Olive Owner", email: "olive@example.com" }).await?;
    let teammate = create!(User::factory() { name: "Sam Teammate", email: "sam@example.com" }).await?;
    let workspace = Workspace::factory()
        .owned_by(&owner)
        .with_members(std::slice::from_ref(&teammate))
        .create()
        .await?;
    let general = workspace.channels().first_or_fail().await?;
    let random = create!(workspace.channels() { name: "random" }).await?;

    Ok(Team {
        owner,
        teammate,
        workspace,
        general,
        random,
    })
}

fn channel_url(workspace: &Workspace, channel: &Channel) -> String {
    format!("/workspaces/{}/channels/{}", workspace.slug, channel.id)
}

#[laravel::test]
async fn unread_counts_rise_with_new_messages_and_clear_once_read(app: Application) -> laravel::Result<()> {
    let Team {
        owner,
        teammate,
        workspace,
        general,
        random,
    } = team().await?;
    let members = format!("/workspaces/{}/members", workspace.slug);
    let general_key = format!("unread.{}", general.id);

    // Caches the teammate's empty counts, so the posts below must invalidate them...
    app.get(&members)
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .has_count("unread", 0);

    for body in ["First!", "Second"] {
        app.post(format!("{}/messages", channel_url(&workspace, &general)))
            .acting_as(&owner)
            .form([("body", body)])
            .await
            .assert_redirect();
    }

    app.get(&members)
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .equals(&general_key, 2);
    app.get(&members)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .has_count("unread", 0);

    app.get(channel_url(&workspace, &random))
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .equals(&general_key, 2);
    app.get(channel_url(&workspace, &general))
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .has_count("unread", 0);
    app.get(&members)
        .acting_as(&teammate)
        .await
        .assert_inertia()
        .has_count("unread", 0);

    Ok(())
}

#[laravel::test]
async fn mentioning_a_member_emails_them_and_nobody_else(app: Application) -> laravel::Result<()> {
    let Team {
        owner,
        teammate,
        workspace,
        general,
        ..
    } = team().await?;
    let bystander = User::factory().create().await?;
    workspace
        .members()
        .attach((&bystander, joined!(Membership { role: Role::Member })))
        .await?;
    let outsider = create!(User::factory() { email: "sam@elsewhere.test" }).await?;
    let notifications = notification::fake();

    app.post(format!("{}/messages", channel_url(&workspace, &general)))
        .acting_as(&owner)
        .form([("body", "Hey @Sam, can you review this? Thanks @olive.")])
        .await
        .assert_redirect();

    notifications.assert_sent_times::<Mentioned>(1);
    notifications.assert_sent_to_where::<Mentioned>(&teammate, |sent| {
        sent.mail()
            .is_some_and(|mail| mail.subject() == "Olive Owner mentioned you in #general")
    });
    notifications.assert_not_sent_to::<Mentioned>(&owner);
    notifications.assert_not_sent_to::<Mentioned>(&bystander);
    notifications.assert_not_sent_to::<Mentioned>(&outsider);

    Ok(())
}

#[laravel::test]
async fn the_digest_lists_unread_channels_for_members_who_have_some(app: Application) -> laravel::Result<()> {
    let Team {
        owner,
        teammate,
        general,
        random,
        ..
    } = team().await?;
    Message::factory()
        .count(2)
        .for_(Message::channel, &general)
        .for_(Message::user, &owner)
        .create()
        .await?;
    Message::factory()
        .for_(Message::channel, &random)
        .for_(Message::user, &owner)
        .create()
        .await?;
    let notifications = notification::fake();

    app.job(SendUnreadDigests).await.assert_succeeded();

    notifications.assert_sent_to_where::<UnreadDigest>(&teammate, |sent| {
        let lines = &sent.notification().lines;
        sent.notification().total() == 3
            && lines
                .iter()
                .map(|line| (line.channel.as_str(), line.unread))
                .collect::<Vec<_>>()
                == [("general", 2), ("random", 1)]
    });
    notifications.assert_not_sent_to::<UnreadDigest>(&owner);

    Ok(())
}
