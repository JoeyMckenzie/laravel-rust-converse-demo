use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;

use crate::config::reverb::BrowserReverb;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => SharedAuth { user: user.as_ref().map(SharedUser::from) },
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
            reverb => reverb(),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

/// How the browser reaches Reverb, or `None` when broadcasts don't go to Reverb.
fn reverb() -> Option<BrowserReverb> {
    let config = laravel::config();
    let reverb = config.section::<BrowserReverb>();

    (config.broadcasting.default == "reverb" && reverb.key.is_some()).then(|| reverb.clone())
}

#[derive(Serialize)]
struct SharedAuth<'a> {
    user: Option<SharedUser<'a>>,
}

#[derive(Serialize)]
struct SharedUser<'a> {
    id: i64,
    name: &'a str,
    email: &'a str,
    verified: bool,
}

impl<'a> From<&'a User> for SharedUser<'a> {
    fn from(user: &'a User) -> Self {
        Self {
            id: user.id,
            name: &user.name,
            email: &user.email,
            verified: user.email_verified_at.is_some(),
        }
    }
}
