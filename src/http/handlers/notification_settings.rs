use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input(fills = User)]
#[validate(authenticated)]
pub struct NotificationSettings {
    pub mention_emails: bool,
    pub digest_emails: bool,
}

pub async fn show(Authenticated(user): Authenticated<User>) -> Page {
    inertia::render(
        "notification-settings/show",
        props! { mentionEmails => user.mention_emails, digestEmails => user.digest_emails },
    )
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(input): Valid<NotificationSettings>,
) -> laravel::Result<Redirect> {
    update!(user { ..input }).await?;
    tracing::info!(
        mention_emails = user.mention_emails,
        digest_emails = user.digest_emails,
        "Notification settings updated"
    );

    Ok(Redirect::back())
}
