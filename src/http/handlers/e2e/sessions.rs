use laravel::auth::Auth;
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct SignIn {
    #[validate(required, email)]
    email: String,
}

/// Signs the browser in as an existing user, skipping the login form.
pub async fn store(auth: Auth<User>, Valid(form): Valid<SignIn>) -> laravel::Result<Json<User>> {
    let user = User::first_where(User::email.eq(&form.email))
        .await?
        .ok_or_else(|| laravel::abort(404))?;

    auth.login(&user).await?;

    Ok(Json(user))
}
