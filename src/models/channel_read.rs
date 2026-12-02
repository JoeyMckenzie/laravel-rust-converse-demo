use laravel::model::{BelongsTo, model, row};
use laravel::time::Timestamp;

use crate::models::{Channel, User};

/// The newest message a user has seen in a channel; anything newer from someone else is unread.
#[model]
pub struct ChannelRead {
    pub id: i64,
    pub user_id: i64,
    pub channel_id: i64,
    pub last_read_message_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub channel: BelongsTo<Channel>,
}

impl ChannelRead {
    pub async fn record(user: &User, channel: &Channel, last_read_message_id: i64) -> laravel::Result<()> {
        let read = row!(ChannelRead {
            user_id: user.id,
            channel_id: channel.id,
            last_read_message_id,
        });

        ChannelRead::upsert(
            [read],
            [ChannelRead::user_id, ChannelRead::channel_id],
            [ChannelRead::last_read_message_id],
        )
        .await?;

        Ok(())
    }
}
