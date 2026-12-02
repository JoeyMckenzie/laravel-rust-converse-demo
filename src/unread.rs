//! Unread message counts. Postgres holds each user's read position per channel; Redis caches the
//! counts per user and workspace so the sidebar doesn't recount on every page.

use std::collections::BTreeMap;

use laravel::cache;
use laravel::db::{self, col};
use laravel::prelude::*;
use typeshare::typeshare;

use crate::models::{Channel, ChannelRead, Message, User, Workspace};

/// Unread messages per channel ID. Channels with nothing unread are left out.
#[typeshare(serialized_as = "HashMap<I54, I54>")]
pub type Counts = BTreeMap<i64, i64>;

#[derive(db::FromRow)]
struct ChannelCount {
    channel_id: i64,
    unread: i64,
}

fn key(user_id: i64, workspace_id: i64) -> String {
    format!("unread:{user_id}:{workspace_id}")
}

pub async fn counts(user: &User, workspace: &Workspace) -> laravel::Result<Counts> {
    let (user_id, workspace_id) = (user.id, workspace.id);

    cache::remember(&key(user_id, workspace_id), 1.day(), async move || {
        tracing::debug!(
            user.id = user_id,
            workspace.id = workspace_id,
            "Unread counts not cached, counting"
        );
        let rows: Vec<ChannelCount> = db::table("messages as m")
            .join("channels as c", col("c.id").eq(col("m.channel_id")))
            .left_join(
                "channel_reads as r",
                col("r.channel_id").eq(col("m.channel_id")) & col("r.user_id").eq(user_id),
            )
            .filter(
                col("c.workspace_id").eq(workspace_id)
                    & col("m.user_id").ne(user_id)
                    & col("m.id").gt(db::raw!("coalesce(r.last_read_message_id, 0)")),
            )
            .select(("m.channel_id", col("*").count().alias("unread")))
            .group_by(["m.channel_id"])
            .get()
            .await?;

        Ok(rows.into_iter().map(|row| (row.channel_id, row.unread)).collect())
    })
    .await
}

/// Marks everything in `channel` read for `user`, and returns their counts without it. The read
/// position only moves, and the cache only resets, when the channel had something unread.
pub async fn mark_read(user: &User, workspace: &Workspace, channel: &Channel) -> laravel::Result<Counts> {
    let mut counts = counts(user, workspace).await?;

    if counts.remove(&channel.id).is_some() {
        let latest: Option<i64> = channel.messages().max(Message::id).await?;
        if let Some(latest) = latest {
            ChannelRead::record(user, channel, latest).await?;
            tracing::debug!(
                channel.id = channel.id,
                last_read_message_id = latest,
                "Channel marked read"
            );
        }
        cache::forget(&key(user.id, workspace.id)).await?;
    }

    Ok(counts)
}

/// Drops every member's cached counts for a workspace, such as after a new message.
pub async fn forget(workspace: &Workspace) -> laravel::Result<()> {
    let members: Vec<i64> = workspace.members().query().pluck(User::id).await?;
    for member in &members {
        cache::forget(&key(*member, workspace.id)).await?;
    }
    tracing::debug!(
        workspace.id = workspace.id,
        members = members.len(),
        "Unread counts forgotten"
    );

    Ok(())
}
