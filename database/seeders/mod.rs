mod users;
mod workspaces;

use laravel::db::seeder;
use laravel::model::Faker;

pub use users::users;
pub use workspaces::workspaces;

/// Seed a demo database: a cast of named accounts, their workspaces, and a crowd of fake teams.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    Faker::seed(2026);

    users().await?;
    workspaces().await?;

    Ok(())
}
