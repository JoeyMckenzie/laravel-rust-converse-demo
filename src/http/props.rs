//! The model shapes that Inertia pages receive. `cargo test` exports every `#[ts(export)]`
//! type into `resources/js/types/generated.ts`. ts-rs types `i64` as `bigint`, but `serde_json`
//! sends a plain number, so every `i64` field says `#[ts(type = "number")]`.

use laravel::model::Joined;
use laravel::time::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use crate::models::{Attachment, Channel, Membership, Message, Role, User, Workspace};

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct WorkspaceSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub slug: String,
}

impl From<&Workspace> for WorkspaceSummary {
    fn from(workspace: &Workspace) -> Self {
        Self {
            id: workspace.id,
            name: workspace.name.clone(),
            slug: workspace.slug.clone(),
        }
    }
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct ChannelSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub topic: Option<String>,
}

impl From<&Channel> for ChannelSummary {
    fn from(channel: &Channel) -> Self {
        Self {
            id: channel.id,
            name: channel.name.clone(),
            topic: channel.topic.clone(),
        }
    }
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct MessageSummary {
    #[ts(type = "number")]
    pub id: i64,
    #[ts(type = "number")]
    pub user_id: i64,
    pub body: String,
    #[ts(type = "string")]
    pub created_at: Timestamp,
    pub user: Author,
    pub attachments: Vec<AttachmentSummary>,
}

/// Expects the message's `user` and `attachments` to be loaded.
impl From<&Message> for MessageSummary {
    fn from(message: &Message) -> Self {
        Self {
            id: message.id,
            user_id: message.user_id,
            body: message.body.clone(),
            created_at: message.created_at,
            user: Author {
                id: message.user.id,
                name: message.user.name.clone(),
            },
            attachments: message.attachments.iter().map(AttachmentSummary::from).collect(),
        }
    }
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct Author {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct AttachmentSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub content_type: Option<String>,
    #[ts(type = "number")]
    pub size: i64,
}

impl From<&Attachment> for AttachmentSummary {
    fn from(attachment: &Attachment) -> Self {
        Self {
            id: attachment.id,
            name: attachment.name.clone(),
            content_type: attachment.content_type.clone(),
            size: attachment.size,
        }
    }
}

#[derive(Serialize, TS)]
#[ts(export, export_to = "generated.ts")]
pub struct MemberSummary {
    #[ts(type = "number")]
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: Role,
}

impl From<&Joined<User, Membership>> for MemberSummary {
    fn from(member: &Joined<User, Membership>) -> Self {
        Self {
            id: member.id,
            name: member.name.clone(),
            email: member.email.clone(),
            role: member.join.role,
        }
    }
}
