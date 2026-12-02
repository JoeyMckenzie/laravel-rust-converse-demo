use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewUser {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, email)]
    email: String,
    #[serde(default)]
    unverified: bool,
}

/// Creates a user from the factory, whose password is always `password`.
pub async fn store(Valid(form): Valid<NewUser>) -> laravel::Result<Json<User>> {
    let factory = if form.unverified {
        User::factory().unverified()
    } else {
        User::factory()
    };

    let user = factory.create().name(&form.name).email(&form.email).await?;

    Ok(Json(user))
}
