mod messages;

use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

pub use messages::{notify_mentions, refresh_unread_counts};

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
