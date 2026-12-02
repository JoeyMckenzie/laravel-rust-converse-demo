use app::models::{Channel, Message, User, Workspace};
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

#[laravel::test]
async fn members_search_messages_across_their_workspace_channels_only(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&user).create().await?;
    let general = workspace.channels().first_or_fail().await?;
    let random = create!(workspace.channels() { name: "random" }).await?;
    let elsewhere: Channel = Workspace::factory().create().await?.channels().first_or_fail().await?;

    let deploy =
        create!(Message::factory() { channel: &general, user: &user, body: "The deploy finished at noon" }).await?;
    let rollback =
        create!(Message::factory() { channel: &random, user: &user, body: "Rolling back the deploy now" }).await?;
    create!(Message::factory() { channel: &random, user: &user, body: "Lunch is here" }).await?;
    create!(Message::factory() { channel: &elsewhere, body: "Another workspace's deploy" }).await?;
    let url = format!("/workspaces/{}/search", workspace.slug);

    app.get(format!("{url}?q=deploy"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("search/index")
        .equals("q", "deploy")
        .has_count("results.data", 2)
        .satisfies("results.data", |results: Vec<Value>| {
            let mut ids: Vec<i64> = results.iter().filter_map(|message| message["id"].as_i64()).collect();
            ids.sort_unstable();
            ids == [deploy.id, rollback.id]
        })
        .equals("results.data.0.user.name", user.name.as_str());

    app.get(&url).acting_as(&user).await.assert_inertia().missing("results");

    app.get(format!("{url}?q=deploy"))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_not_found();

    Ok(())
}
