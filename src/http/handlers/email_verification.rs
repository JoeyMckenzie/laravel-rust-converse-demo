use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::inertia;
use laravel::prelude::*;
use serde::Serialize;
use ts_rs::TS;

use crate::http::handlers::dashboard;
use crate::models::User;

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct VerifyEmailProps {
    pub email: String,
}

#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(dashboard::show, ()).into_response();
    }

    inertia::render(
        "auth/verify-email",
        VerifyEmailProps {
            email: user.email.clone(),
        },
    )
    .into_response()
}

pub async fn store(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(dashboard::show, ()));
    }

    verification.send_link(&user).await?;
    tracing::info!("Verification link resent");

    Ok(Redirect::back().with("status", "We've sent you a new verification link."))
}
