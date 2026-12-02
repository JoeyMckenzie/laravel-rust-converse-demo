use laravel::model::create;
use laravel::prelude::*;

use crate::http::handlers::workspaces::channels::messages::share_change;
use crate::models::{Message, MessagePolicy, Reaction, ReactionPolicy, User};

#[laravel::input]
#[validate(authorize(MessagePolicy::react, route("message")))]
pub struct NewReaction {
    #[validate(required, one_of("👍", "❤️", "😂", "🎉", "👀", "🚀"))]
    emoji: String,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    message: Message,
    Valid(form): Valid<NewReaction>,
) -> laravel::Result<Redirect> {
    let reacted = message
        .reactions()
        .filter(Reaction::user_id.eq(user.id) & Reaction::emoji.eq(&form.emoji))
        .exists()
        .await?;
    if !reacted {
        create!(message.reactions() { user: &user, emoji: &form.emoji }).await?;
        tracing::info!(message.id = message.id, emoji = %form.emoji, "Reaction added");
    }

    share_change(message).await?;

    Ok(Redirect::back())
}

pub async fn destroy(user: Authenticated<User>, message: Message, reaction: Reaction) -> laravel::Result<Redirect> {
    user.authorize(ReactionPolicy::delete, &reaction).await?;

    tracing::info!(message.id = message.id, emoji = %reaction.emoji, "Reaction removed");
    reaction.delete().await?;

    share_change(message).await?;

    Ok(Redirect::back())
}
