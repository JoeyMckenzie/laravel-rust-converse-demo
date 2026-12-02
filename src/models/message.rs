use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Attachment, Channel, User};

#[model]
pub struct Message {
    pub id: i64,
    pub channel_id: i64,
    pub user_id: i64,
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
