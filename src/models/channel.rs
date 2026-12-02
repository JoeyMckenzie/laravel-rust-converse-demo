use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Message, Workspace};

#[model]
pub struct Channel {
    pub id: i64,
    pub workspace_id: i64,
    pub name: String,
    pub topic: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub workspace: BelongsTo<Workspace>,
    #[has_many]
    pub messages: HasMany<Message>,
}

#[factory(Channel)]
pub struct ChannelFactory;

impl ChannelFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Channel> {
        let topic = fake.boolean(70).then(|| fake.sentence());

        create!(Channel {
            workspace: Workspace::factory(),
            name: fake.unique().word(),
            topic,
        })
    }
}
