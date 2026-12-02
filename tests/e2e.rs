use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

// The fixtures themselves run under Playwright, since `refresh_database` refuses `APP_ENV=e2e`...
#[laravel::test]
async fn e2e_fixtures_do_not_exist_outside_the_e2e_environment(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { email: "ada@example.com" }).await?;

    app.post("/e2e/sessions")
        .json(json!({ "email": "ada@example.com" }))
        .await
        .assert_not_found()
        .assert_guest();
    app.post("/e2e/database").json(json!({})).await.assert_not_found();
    app.assert_model_exists(&user).await;

    Ok(())
}
