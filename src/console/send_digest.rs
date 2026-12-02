use laravel::console::{Console, command};

use crate::jobs::SendUnreadDigests;

/// Queue the unread digest emails now instead of waiting for 08:00...
#[command("digest:send")]
async fn send_digest(console: &mut Console) -> laravel::Result<()> {
    SendUnreadDigests.dispatch().await?;
    console.line("Queued the unread digest.");

    Ok(())
}
