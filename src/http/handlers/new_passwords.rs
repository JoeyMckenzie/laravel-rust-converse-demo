use laravel::auth::Passwords;
use laravel::hash::Password;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use serde::Serialize;
use ts_rs::TS;

use crate::http::handlers::sessions;
use crate::models::User;

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct ResetPasswordProps {
    pub token: String,
    pub email: String,
}

#[laravel::input]
#[derive(TS)]
#[ts(export, export_to = "generated.ts")]
#[validate(anyone)]
pub struct ResetPassword {
    #[validate(required)]
    token: String,
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required, password, confirmed)]
    #[ts(type = "string")]
    password: Password,
}

#[laravel::query]
pub struct ResetLink {
    #[default]
    email: String,
}

#[laravel::auth::page(reset_password)]
pub async fn create(Params(token): Params<String>, Query(ResetLink { email }): Query<ResetLink>) -> Page {
    inertia::render("auth/reset-password", ResetPasswordProps { token, email })
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ResetPassword>) -> laravel::Result<Redirect> {
    passwords.reset(&form.email, &form.token, &form.password).await?;
    tracing::info!(email = %form.email, "Password reset");

    Ok(redirect!(sessions::create).with("status", "Your password has been reset. Log in with your new password."))
}
