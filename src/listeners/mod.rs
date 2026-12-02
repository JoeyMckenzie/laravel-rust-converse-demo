mod messages;

use laravel::event::{Event, listener};

use crate::events::ExampleEvent;

pub use messages::{forget_unread_counts, notify_mentions};

#[listener]
pub async fn handle_example(event: Event<ExampleEvent>) {
    tracing::info!(id = event.id, "Example event received");
}
