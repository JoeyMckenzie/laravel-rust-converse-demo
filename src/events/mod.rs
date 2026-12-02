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
