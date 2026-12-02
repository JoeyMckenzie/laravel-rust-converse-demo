use app::models::{Channel, User, Workspace};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// Channel authorization signs with Reverb's secret, so these tests configure a Reverb connection.
fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "converse"),
            ("REVERB_APP_KEY", "converse-key"),
            ("REVERB_APP_SECRET", "converse-secret"),
        ])
        .create()
}

async fn subscribe(app: &Application, user: &User, channel_name: &str) -> TestResponse {
    app.post("/broadcasting/auth")
        .acting_as(user)
        .form([("socket_id", "123.456"), ("channel_name", channel_name)])
        .await
}

#[laravel::test(app = app_with_reverb)]
async fn only_workspace_members_can_follow_its_channels_and_presence(app: Application) -> laravel::Result<()> {
    let member = User::factory().create().await?;
    let outsider = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&member).create().await?;
    let channel: Channel = workspace.channels().first_or_fail().await?;

    let chat = format!("private-channels.{}", channel.id);
    subscribe(&app, &member, &chat)
        .await
        .assert_ok()
        .assert_json_path_where("auth", |auth: String| auth.starts_with("converse-key:"));
    subscribe(&app, &outsider, &chat).await.assert_forbidden();

    let presence = format!("presence-workspaces.{}", workspace.slug);
    let response = subscribe(&app, &member, &presence).await;
    response.assert_ok();
    let data: Value = serde_json::from_str(response.json()["channel_data"].as_str().expect("channel data"))?;
    assert_eq!(data["user_id"], member.id.to_string());
    assert_eq!(data["user_info"], json!({ "id": member.id, "name": member.name }));
    subscribe(&app, &outsider, &presence).await.assert_forbidden();

    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn people_follow_only_their_own_unread_counts(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    subscribe(&app, &user, &format!("private-users.{}", user.id))
        .await
        .assert_ok();
    subscribe(&app, &user, &format!("private-users.{}", other.id))
        .await
        .assert_forbidden();

    Ok(())
}
