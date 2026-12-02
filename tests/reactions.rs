use app::events::MessageUpdated;
use app::models::{Membership, Message, Reaction, Role, User, Workspace};
use laravel::broadcast;
use laravel::model::{create, joined};
use laravel::testing::prelude::*;

#[laravel::test]
async fn members_react_once_per_emoji_and_remove_only_their_own(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let ada = User::factory().create().await?;
    let grace = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&ada).create().await?;
    workspace
        .members()
        .attach((&grace, joined!(Membership { role: Role::Member })))
        .await?;
    let channel = workspace.channels().first_or_fail().await?;
    let message = create!(Message::factory() { channel: &channel, user: &ada }).await?;
    let url = format!(
        "/workspaces/{}/channels/{}/messages/{}/reactions",
        workspace.slug, channel.id, message.id
    );

    for _ in 0..2 {
        app.post(&url)
            .acting_as(&grace)
            .form([("emoji", "🎉")])
            .await
            .assert_redirect();
    }
    app.post(&url)
        .acting_as(&ada)
        .form([("emoji", "🎉")])
        .await
        .assert_redirect();
    app.post(&url)
        .acting_as(&grace)
        .form([("emoji", "🦀")])
        .await
        .assert_invalid(&["emoji"]);
    app.post(&url)
        .acting_as(&User::factory().create().await?)
        .form([("emoji", "🎉")])
        .await
        .assert_not_found();

    assert_eq!(message.reactions().count().await?, 2);
    broadcasts.assert_broadcasted_times::<MessageUpdated>(3);
    broadcasts.assert_broadcasted_where::<MessageUpdated>(|event| {
        event.payload["message"]["reactions"].as_array().map(Vec::len) == Some(2)
    });

    let graces = message
        .reactions()
        .filter(Reaction::user_id.eq(grace.id))
        .first_or_fail()
        .await?;
    app.delete(format!("{url}/{}", graces.id))
        .acting_as(&ada)
        .await
        .assert_not_found();
    app.delete(format!("{url}/{}", graces.id))
        .acting_as(&grace)
        .await
        .assert_redirect();

    app.assert_model_missing(&graces).await;
    assert_eq!(message.reactions().count().await?, 1);

    Ok(())
}
