use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Changes, Faker, HasMany, Hooks, IntoCreate, create, factory, model};
use laravel::search::Searchable;
use laravel::time::Timestamp;

use crate::models::{Attachment, Channel, Reaction, User, Workspace};

#[model(searchable, hooks)]
pub struct Message {
    pub id: i64,
    #[search(filterable)]
    pub channel_id: i64,
    pub user_id: i64,
    #[search(full_text)]
    pub body: String,
    pub edited_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub channel: BelongsTo<Channel>,
    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub attachments: HasMany<Attachment>,
    #[has_many]
    pub reactions: HasMany<Reaction>,
}

impl Message {
    pub async fn workspace(&self) -> laravel::Result<Workspace> {
        let channel = Channel::find_or_fail(self.channel_id).await?;

        Workspace::find_or_fail(channel.workspace_id).await
    }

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

impl Hooks for Message {
    /// Labels a message "edited" whenever its body changes, wherever the change comes from.
    fn updating(&mut self, changes: &Changes<Self>) -> impl Future<Output = laravel::Result<()>> + Send {
        if changes.has(Message::body) {
            self.edited_at = Some(laravel::now().timestamp());
        }

        std::future::ready(Ok(()))
    }
}

pub struct MessagePolicy;

#[policy]
impl MessagePolicy {
    /// Only a message's author edits it.
    pub async fn update(user: &User, message: &Message) -> laravel::Result<Access> {
        if !message.workspace().await?.has_member(user).await? {
            return Ok(Access::deny_as_not_found());
        }

        if message.user_id == user.id {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("Only the author can edit a message."))
        }
    }

    /// Authors delete their own messages, and the workspace owner deletes anyone's.
    pub async fn delete(user: &User, message: &Message) -> laravel::Result<Access> {
        let workspace = message.workspace().await?;
        if !workspace.has_member(user).await? {
            return Ok(Access::deny_as_not_found());
        }

        if message.user_id == user.id || workspace.owner_id == user.id {
            Ok(Access::allow())
        } else {
            Ok(Access::deny(
                "Only the author or the workspace owner can delete a message.",
            ))
        }
    }

    pub async fn react(user: &User, message: &Message) -> laravel::Result<Access> {
        if message.workspace().await?.has_member(user).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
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
