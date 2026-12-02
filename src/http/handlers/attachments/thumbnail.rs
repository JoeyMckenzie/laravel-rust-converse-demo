use laravel::prelude::*;
use laravel::storage::{self, FileResponse};

use crate::models::{Attachment, AttachmentPolicy, User};

/// Shows an image's thumbnail, or the original until the queued thumbnail exists.
pub async fn show(user: Authenticated<User>, attachment: Attachment) -> laravel::Result<FileResponse> {
    user.authorize(AttachmentPolicy::view, &attachment).await?;

    if !attachment.is_image() {
        return Err(laravel::abort(404));
    }

    storage::response(attachment.thumbnail_path.as_ref().unwrap_or(&attachment.path))
}
