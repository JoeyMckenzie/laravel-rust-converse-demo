use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde::Serialize;
use typeshare::typeshare;

use crate::http::props::Id;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;

        Ok(props! {
            name => laravel::config().app.name.clone(),
            auth => SharedAuth { user: user.as_ref().map(SharedUser::from) },
            status => request.session().ok().and_then(|session| session.get::<String>("status")),
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("error")
    }

    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }
}

#[typeshare]
#[derive(Serialize)]
pub struct SharedAuth<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<SharedUser<'a>>,
}

#[typeshare]
#[derive(Serialize)]
pub struct SharedUser<'a> {
    pub id: Id,
    pub name: &'a str,
    pub email: &'a str,
    pub verified: bool,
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
