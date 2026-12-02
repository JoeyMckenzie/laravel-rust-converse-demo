pub mod thumbnail;

use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Attachment, AttachmentPolicy, User};

pub async fn show(user: Authenticated<User>, attachment: Attachment) -> laravel::Result<FileResponse> {
    user.authorize(AttachmentPolicy::view, &attachment).await?;

    let file = if attachment.is_image() {
        storage::response(&attachment.path)?
    } else {
        storage::download(&attachment.path)?
    };

    Ok(file.name(&attachment.name))
}
