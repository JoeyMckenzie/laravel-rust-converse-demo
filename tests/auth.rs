use app::http::handlers::{dashboard, email_verification, sessions};
use app::models::User;
use laravel::auth::{ResetPasswordEmail, VerificationEmail};
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_redirected_from_the_dashboard_to_login(app: Application) -> laravel::Result<()> {
    app.get("/dashboard")
        .await
        .assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_can_register_and_are_asked_to_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    let response = app
        .post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "Taylor@Example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await;

    let user = User::first_where(User::email.eq("taylor@example.com"))
        .await?
        .expect("user was created");
    response
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);
    assert_eq!(mail.queued::<VerificationEmail>().len(), 1);

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verification::show)?);

    Ok(())
}

#[laravel::test]
async fn registration_rejects_a_taken_email(app: Application) -> laravel::Result<()> {
    create!(User::factory() { email: "taylor@example.com" }).await?;

    app.post("/register")
        .form([
            ("name", "Taylor"),
            ("email", "TAYLOR@example.com"),
            ("password", "correct-horse-battery"),
            ("password_confirmation", "correct-horse-battery"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_verify_their_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let mut user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(dashboard::show)?);

    user.refresh().await?;
    assert!(user.email_verified_at.is_some());
    app.get("/dashboard").acting_as(&user).await.assert_ok();

    Ok(())
}

#[laravel::test]
async fn users_can_log_in_and_out(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    let response = app
        .post("/login")
        .form([("email", user.email.to_uppercase().as_str()), ("password", "password")])
        .await;
    response
        .assert_redirect_to(route!(dashboard::show)?)
        .assert_authenticated_as(&user);

    app.get("/dashboard").with_cookies_from(&response).await.assert_ok();

    app.delete("/logout")
        .acting_as(&user)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn login_is_throttled_after_five_failed_attempts(app: Application) -> laravel::Result<()> {
    let user = create!(User::factory() { password: "password" }).await?;

    for _ in 0..5 {
        app.post("/login")
            .form([("email", user.email.as_str()), ("password", "wrong")])
            .await
            .assert_invalid(&["email"]);
    }

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
        .assert_status(429)
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_can_reset_their_password(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password-123"),
            ("password_confirmation", "new-password-123"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password-123")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
