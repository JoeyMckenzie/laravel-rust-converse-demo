use app::models::{Attachment, User};
use app::seeders;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_demo_seed_gives_the_test_user_a_workspace_they_own_and_one_they_cannot_see(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    app.seed(seeders::database).await;

    let tester = User::first_where(User::email.eq("test@example.com"))
        .await?
        .expect("test user");

    app.get("/workspaces/converse-demo")
        .acting_as(&tester)
        .await
        .assert_redirect();
    app.get("/workspaces/converse-demo/members")
        .acting_as(&tester)
        .await
        .assert_inertia()
        .has_count("unread", 2);
    app.get("/workspaces/bletchley-park")
        .acting_as(&tester)
        .await
        .assert_status(404);

    let mockup = Attachment::first_where(Attachment::name.eq("onboarding.png"))
        .await?
        .expect("seeded mockup");
    disk.assert_exists(&mockup.thumbnail_path.expect("thumbnail generated"))
        .await;

    Ok(())
}
