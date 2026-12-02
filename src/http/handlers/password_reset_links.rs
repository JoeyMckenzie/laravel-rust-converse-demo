use laravel::auth::Passwords;
use laravel::inertia::{self, Page};
use laravel::prelude::*;
use ts_rs::TS;

use crate::models::User;

#[laravel::input]
#[derive(TS)]
#[ts(export, export_to = "generated.ts")]
#[validate(anyone)]
pub struct ForgotPassword {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("auth/forgot-password", ())
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<ForgotPassword>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;
    // The response never says whether the account exists; the log may.
    tracing::info!(email = %form.email, "Password reset link requested");

    Ok(Redirect::back().with("status", "If that email has an account, we've sent it a reset link."))
}
