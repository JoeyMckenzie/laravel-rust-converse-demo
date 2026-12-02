use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{Channel, User, Workspace};

#[laravel::input]
#[validate(anyone)]
pub struct NewWorkspace {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email)]
    owner: String,
    #[serde(default)]
    members: Vec<String>,
    #[serde(default)]
    channels: Vec<String>,
}

/// Creates a workspace from the factory with its owner, members, `#general`, and any extra channels,
/// all looked up or named by the test.
pub async fn store(Valid(form): Valid<NewWorkspace>) -> laravel::Result<Json<Value>> {
    let owner = User::first_where(User::email.eq(&form.owner))
        .await?
        .ok_or_else(|| laravel::abort(404))?;
    let members = User::query().filter(User::email.is_in(&form.members)).get().await?;
    let names = form.channels.clone();

    let workspace = Workspace::factory()
        .owned_by(&owner)
        .with_members(&members)
        .has(
            Workspace::channels,
            Channel::factory()
                .count(names.len())
                .sequence(move |channel, _, index| channel.name(names[index].clone())),
        )
        .create()
        .slug(form.name.slug())
        .name(&form.name)
        .await?;
    let channels = workspace.channels().order_by(Channel::name).get().await?;

    Ok(Json(json!({ "workspace": workspace, "channels": channels })))
}
