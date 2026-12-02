use app::http::handlers::workspaces::channels;
use app::models::{Channel, Role, User, Workspace};
use laravel::testing::prelude::*;

async fn create_workspace(app: &Application, owner: &User, name: &str) -> laravel::Result<Workspace> {
    app.post("/workspaces")
        .acting_as(owner)
        .form([("name", name)])
        .await
        .assert_redirect();

    Workspace::query()
        .filter(Workspace::owner_id.eq(owner.id))
        .order_by(Workspace::id.desc())
        .first_or_fail()
        .await
}

#[laravel::test]
async fn creating_a_workspace_makes_the_creator_its_owner_with_a_general_channel(
    app: Application,
) -> laravel::Result<()> {
    let owner = User::factory().create().await?;

    let response = app
        .post("/workspaces")
        .acting_as(&owner)
        .form([("name", "Acme Inc.")])
        .await;

    let mut workspace = Workspace::first_where(Workspace::slug.eq("acme-inc"))
        .await?
        .expect("workspace");
    response.assert_redirect_to(format!("/workspaces/{}", workspace.slug));

    let general = workspace.channels().first_or_fail().await?;
    assert_eq!(general.name, "general");

    workspace.load(Workspace::members).await?;
    assert_eq!(workspace.members.len(), 1);
    assert_eq!(workspace.members[0].id, owner.id);
    assert_eq!(workspace.members[0].join.role, Role::Owner);

    app.get(format!("/workspaces/{}", workspace.slug))
        .acting_as(&owner)
        .await
        .assert_redirect_to(route!(channels::show, &workspace, &general)?);

    Ok(())
}

#[laravel::test]
async fn workspaces_with_the_same_name_get_distinct_slugs(app: Application) -> laravel::Result<()> {
    let first = create_workspace(&app, &User::factory().create().await?, "Acme").await?;
    let second = create_workspace(&app, &User::factory().create().await?, "Acme").await?;

    assert_eq!(first.slug, "acme");
    assert_ne!(second.slug, first.slug);
    assert!(second.slug.starts_with("acme-"));

    Ok(())
}

#[laravel::test]
async fn non_members_cannot_tell_a_workspace_exists(app: Application) -> laravel::Result<()> {
    let workspace = Workspace::factory()
        .owned_by(&User::factory().create().await?)
        .create()
        .await?;
    let general = workspace.channels().first_or_fail().await?;
    let outsider = User::factory().create().await?;
    let base = format!("/workspaces/{}", workspace.slug);

    app.get(&base).acting_as(&outsider).await.assert_status(404);
    app.get(format!("{base}/members"))
        .acting_as(&outsider)
        .await
        .assert_status(404);
    app.get(format!("{base}/channels/{}", general.id))
        .acting_as(&outsider)
        .await
        .assert_status(404);
    app.post(format!("{base}/channels"))
        .acting_as(&outsider)
        .form([("name", "sneaky")])
        .await
        .assert_status(404);

    assert_eq!(workspace.channels().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn channel_urls_are_scoped_to_their_workspace(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let acme = Workspace::factory().owned_by(&owner).create().await?;
    let globex = Workspace::factory().create().await?;
    let globex_general = globex.channels().first_or_fail().await?;

    app.get(format!("/workspaces/{}/channels/{}", acme.slug, globex_general.id))
        .acting_as(&owner)
        .await
        .assert_status(404);

    Ok(())
}

#[laravel::test]
async fn members_can_create_channels_with_unique_lowercase_names(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&owner).create().await?;
    let url = format!("/workspaces/{}/channels", workspace.slug);

    let response = app
        .post(&url)
        .acting_as(&owner)
        .form([("name", "Design-Reviews"), ("topic", "Show your work")])
        .await;

    let channel = Channel::first_where(Channel::name.eq("design-reviews"))
        .await?
        .expect("channel");
    assert_eq!(channel.workspace_id, workspace.id);
    assert_eq!(channel.topic.as_deref(), Some("Show your work"));
    response.assert_redirect_to(route!(channels::show, &workspace, &channel)?);

    app.post(&url)
        .acting_as(&owner)
        .form([("name", "design-reviews")])
        .await
        .assert_invalid(&["name"]);
    app.post(&url)
        .acting_as(&owner)
        .form([("name", "has spaces")])
        .await
        .assert_invalid(&["name"]);

    assert_eq!(workspace.channels().count().await?, 2);

    Ok(())
}

#[laravel::test]
async fn owners_can_add_existing_users_as_members(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let teammate = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&owner).create().await?;
    let url = format!("/workspaces/{}/members", workspace.slug);

    app.post(&url)
        .acting_as(&owner)
        .form([("email", teammate.email.to_uppercase().as_str())])
        .await
        .assert_redirect();

    assert!(workspace.has_member(&teammate).await?);
    app.get(format!("/workspaces/{}", workspace.slug))
        .acting_as(&teammate)
        .await
        .assert_redirect();

    app.post(&url)
        .acting_as(&owner)
        .form([("email", teammate.email.as_str())])
        .await
        .assert_invalid(&["email"]);
    app.post(&url)
        .acting_as(&owner)
        .form([("email", "nobody@example.com")])
        .await
        .assert_invalid(&["email"]);

    let latecomer = User::factory().create().await?;
    app.post(&url)
        .acting_as(&teammate)
        .form([("email", latecomer.email.as_str())])
        .await
        .assert_status(403);
    assert!(!workspace.has_member(&latecomer).await?);

    Ok(())
}
