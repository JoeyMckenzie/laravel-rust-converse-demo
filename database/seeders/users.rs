use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// The named accounts demos sign in with. Every seeded user's password is `password`.
pub const CAST: [(&str, &str); 5] = [
    ("Test User", "test@example.com"),
    ("Ada Lovelace", "ada@example.com"),
    ("Grace Hopper", "grace@example.com"),
    ("Alan Turing", "alan@example.com"),
    ("Katherine Johnson", "katherine@example.com"),
];

#[seeder]
pub async fn users() -> laravel::Result<()> {
    for (name, email) in CAST {
        create!(User::factory() { name, email }).await?;
    }

    User::factory()
        .unverified()
        .create()
        .name("Margaret Hamilton")
        .email("margaret@example.com")
        .await?;

    User::factory().count(24).create().await?;

    Ok(())
}
