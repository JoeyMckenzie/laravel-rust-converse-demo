use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Channel, Message, User};

#[laravel::input]
#[validate(anyone)]
pub struct NewMessages {
    channel: i64,
    #[validate(required, email)]
    author: String,
    /// Each message's body, numbered from 1, such as `Log entry {n}`.
    #[validate(required)]
    body: String,
    #[validate(between(1, 500))]
    count: usize,
}

/// Creates a channel's history in one go, oldest first, without broadcasting it.
pub async fn store(Valid(form): Valid<NewMessages>) -> laravel::Result<Json<Value>> {
    let channel = Channel::find_or_fail(form.channel).await?;
    let author = User::first_where(User::email.eq(&form.author))
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let body = form.body.clone();

    let messages = Message::factory()
        .for_(Message::channel, &channel)
        .for_(Message::user, &author)
        .count(form.count)
        .sequence(move |message, _, index| message.body(body.replace("{n}", &(index + 1).to_string())))
        .create()
        .await?;
    let ids: Vec<i64> = messages.iter().map(|message| message.id).collect();

    Ok(Json(json!({ "ids": ids })))
}
