use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, model};
use laravel::time::Timestamp;

use crate::models::{Message, User};

/// The emoji people can react with, in the order the picker shows them.
pub const EMOJI: [&str; 6] = ["👍", "❤️", "😂", "🎉", "👀", "🚀"];

/// One person's emoji on a message. Each person adds a given emoji to a message at most once.
#[model]
pub struct Reaction {
    pub id: i64,
    pub message_id: i64,
    pub user_id: i64,
    pub emoji: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub message: BelongsTo<Message>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

pub struct ReactionPolicy;

#[policy]
impl ReactionPolicy {
    #[must_use]
    pub fn delete(user: &User, reaction: &Reaction) -> Access {
        if reaction.user_id == user.id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}
