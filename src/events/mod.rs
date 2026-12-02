use laravel::event::Event;
use laravel::queue::Queueable;

use crate::models::Message;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

#[derive(Event, Queueable)]
pub struct MessagePosted {
    pub message: Message,
}

/// A new message, with its author and attachments, for every open tab on its channel.
#[derive(Event)]
#[event(broadcast(private = "channels.{channel_id}"))]
pub struct MessageCreated {
    #[event(skip)]
    pub channel_id: i64,
    pub message: Message,
}

/// Tells one user's open pages to reload their unread counts, which differ for every member.
#[derive(Event)]
#[event(broadcast(private = "users.{user_id}"))]
pub struct UnreadCountsChanged {
    pub user_id: i64,
}

/// A message's new body or reactions, for every open tab on its channel.
#[derive(Event)]
#[event(broadcast(private = "channels.{channel_id}"))]
pub struct MessageUpdated {
    #[event(skip)]
    pub channel_id: i64,
    pub message: Message,
}

/// A deleted message, for every open tab on its channel to drop.
#[derive(Event)]
#[event(broadcast(private = "channels.{channel_id}"))]
pub struct MessageDeleted {
    #[event(skip)]
    pub channel_id: i64,
    pub message_id: i64,
}
