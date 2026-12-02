use laravel::http::client;
use laravel::prelude::*;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::mailpit::Mailpit;

#[laravel::query]
pub struct Recipient {
    #[validate(required, email)]
    to: String,
}

#[derive(Deserialize)]
struct Search {
    messages: Vec<Summary>,
}

#[derive(Deserialize)]
struct Summary {
    #[serde(rename = "ID")]
    id: String,
}

/// Reads the newest email Mailpit caught for a recipient, or responds `404` when it has none yet.
pub async fn show(Query(recipient): Query<Recipient>) -> laravel::Result<Json<Value>> {
    let mailpit = laravel::config().section::<Mailpit>().url.clone();

    let search: Search = client::get(format!("{mailpit}/api/v1/search"))
        .query([("query", format!("to:\"{}\"", recipient.to)), ("limit", "1".to_owned())])
        .ensure_successful()
        .await?
        .json()?;
    let latest = search.messages.first().ok_or_else(|| laravel::abort(404))?;

    let message: Value = client::get(format!("{mailpit}/api/v1/message/{}", latest.id))
        .ensure_successful()
        .await?
        .json()?;

    Ok(Json(json!({
        "subject": message["Subject"],
        "text": message["Text"],
        "html": message["HTML"],
    })))
}
