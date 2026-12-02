use laravel::prelude::*;
use laravel::process;
use laravel::{cache, db};
use serde_json::{Value, json};

#[laravel::input]
#[validate(anyone)]
pub struct Reset {
    #[validate(regex(r"\A[a-z_]+\z").message("Name a seeder, such as `database` or `users`."))]
    seeder: Option<String>,
}

/// Empties every table but the migrations, forgets cached unread counts and rate limits, then runs
/// the named seeder.
pub async fn store(Valid(reset): Valid<Reset>) -> laravel::Result<Json<Value>> {
    db::query!(
        "DO $$ BEGIN
            EXECUTE (
                SELECT 'TRUNCATE ' || string_agg(format('%I', tablename), ', ') || ' RESTART IDENTITY CASCADE'
                FROM pg_tables
                WHERE schemaname = current_schema() AND tablename <> 'migrations'
            );
        END $$"
    )
    .unprepared()
    .await?;
    cache::flush().await?;

    if let Some(seeder) = &reset.seeder {
        seed(seeder).await?;
    }
    tracing::info!(seeder = reset.seeder.as_deref(), "E2E database reset");

    Ok(Json(json!({ "seeder": reset.seeder })))
}

// Seeders dedupe the seeders they call only inside a `db:seed` run, so run the real command...
async fn seed(seeder: &str) -> laravel::Result<()> {
    let binary = std::env::current_exe()?;

    process::run([binary.as_os_str(), "db:seed".as_ref(), seeder.as_ref()])
        .await?
        .ensure_successful()?;

    Ok(())
}
