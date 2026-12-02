use std::io::Cursor;

use image::ImageFormat;
use laravel::ErrorContext;
use laravel::model::update;
use laravel::queue::{Queueable, job};
use laravel::{storage, task};

use crate::models::Attachment;

/// The longest edge of a thumbnail, in pixels.
const EDGE: u32 = 480;
/// Bigger originals are left without a thumbnail rather than decoded into memory.
const MAX_ORIGINAL_BYTES: u64 = 25 * 1024 * 1024;

#[derive(Queueable)]
pub struct GenerateThumbnail {
    pub attachment: Attachment,
}

#[job(tries = 3)]
impl GenerateThumbnail {
    pub async fn handle(mut self) -> laravel::Result<()> {
        let id = self.attachment.id;
        let original = storage::get_with_limit(&self.attachment.path, MAX_ORIGINAL_BYTES)
            .await
            .with_context(|| format!("attachment `{id}` can't be read for its thumbnail"))?;
        let original_bytes = original.len();
        let thumbnail = task::spawn_blocking(move || shrink(&original))
            .await?
            .with_context(|| format!("attachment `{id}` can't be decoded into a thumbnail"))?;
        tracing::debug!(
            attachment.id = id,
            original_bytes,
            thumbnail_bytes = thumbnail.len(),
            "Thumbnail rendered"
        );

        let path = format!("thumbnails/{}.png", self.attachment.id);
        storage::put(&path, thumbnail).await?;
        update!(self.attachment { thumbnail_path: Some(path.clone()) }).await?;
        tracing::info!(attachment.id = id, %path, "Thumbnail stored");

        Ok(())
    }
}

fn shrink(original: &[u8]) -> image::ImageResult<Vec<u8>> {
    let mut png = Cursor::new(Vec::new());
    image::load_from_memory(original)?
        .thumbnail(EDGE, EDGE)
        .write_to(&mut png, ImageFormat::Png)?;

    Ok(png.into_inner())
}
