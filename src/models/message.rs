use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::search::Searchable;
use laravel::time::Timestamp;

use crate::models::{Attachment, Channel, User};

#[model(searchable)]
pub struct Message {
    pub id: i64,
    #[search(filterable)]
    pub channel_id: i64,
    pub user_id: i64,
    #[search(full_text)]
    pub body: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub channel: BelongsTo<Channel>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub attachments: HasMany<Attachment>,
}

impl Message {
    /// The lowercase handles this message @mentions, such as `ada` for "thanks @Ada!".
    #[must_use]
    pub fn mentions(&self) -> Vec<String> {
        let mut handles: Vec<String> = self
            .body
            .split_whitespace()
            .filter_map(|word| word.strip_prefix('@'))
            .map(|handle| {
                handle
                    .trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
                    .to_lowercase()
            })
            .filter(|handle| !handle.is_empty())
            .collect();
        handles.sort();
        handles.dedup();
        handles
    }
}

impl Searchable for Message {}

#[factory(Message)]
pub struct MessageFactory;

impl MessageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Message> {
        let sentences = fake.number(1..=3);
        let body = (0..sentences).map(|_| fake.sentence()).collect::<Vec<_>>().join(" ");

        create!(Message {
            channel: Channel::factory(),
            user: User::factory(),
            body,
        })
    }
}
