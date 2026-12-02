//! The model shapes that Inertia pages receive. `npm run types:generate` mirrors every
//! `#[typeshare]` type into `resources/js/types/generated.ts`.

use laravel::model::Joined;
use laravel::time::Timestamp;
use serde::Serialize;
use typeshare::typeshare;

use crate::models::{Attachment, Channel, Membership, Message, Role, User, Workspace};

// Typeshare refuses i64 because JavaScript numbers lose precision past 2^53; IDs never get there...
#[typeshare(serialized_as = "I54")]
pub type Id = i64;

#[typeshare]
#[derive(Serialize)]
pub struct WorkspaceSummary {
    pub id: Id,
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

#[typeshare]
#[derive(Serialize)]
pub struct ChannelSummary {
    pub id: Id,
    pub name: String,
    // Typeshare writes `Option` as an optional field, so leave it out rather than send null...
    #[serde(skip_serializing_if = "Option::is_none")]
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

#[typeshare]
#[derive(Serialize)]
pub struct MessageSummary {
    pub id: Id,
    pub user_id: Id,
    pub body: String,
    #[typeshare(serialized_as = "String")]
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

#[typeshare]
#[derive(Serialize)]
pub struct Author {
    pub id: Id,
    pub name: String,
}

#[typeshare]
#[derive(Serialize)]
pub struct AttachmentSummary {
    pub id: Id,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<String>,
    #[typeshare(serialized_as = "I54")]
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

#[typeshare]
#[derive(Serialize)]
pub struct MemberSummary {
    pub id: Id,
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
