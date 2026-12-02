use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Channel, Message, User, Workspace};

/// A file uploaded with a message. The file lives on the default disk at `path`; images also get a
/// queued thumbnail at `thumbnail_path`.
#[model]
pub struct Attachment {
    pub id: i64,
    pub message_id: i64,
    pub name: String,
    #[serde(skip)]
    pub path: String,
    pub content_type: Option<String>,
    pub size: i64,
    #[serde(skip)]
    pub thumbnail_path: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub message: BelongsTo<Message>,
}

impl Attachment {
    #[must_use]
    pub fn is_image(&self) -> bool {
        self.content_type
            .as_deref()
            .is_some_and(|content_type| content_type.starts_with("image/"))
    }

    pub async fn workspace(&self) -> laravel::Result<Workspace> {
        let message = Message::find_or_fail(self.message_id).await?;
        let channel = Channel::find_or_fail(message.channel_id).await?;

        Workspace::find_or_fail(channel.workspace_id).await
    }
}

pub struct AttachmentPolicy;

#[policy]
impl AttachmentPolicy {
    pub async fn view(user: &User, attachment: &Attachment) -> laravel::Result<Access> {
        if attachment.workspace().await?.has_member(user).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }
}

#[factory(Attachment)]
pub struct AttachmentFactory;

impl AttachmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Attachment> {
        let name = format!("{}.pdf", fake.slug());

        create!(Attachment {
            message: Message::factory(),
            path: format!("attachments/{}.pdf", fake.ulid()),
            name,
            content_type: "application/pdf",
            size: fake.number(10_000..=2_000_000),
        })
    }
}
