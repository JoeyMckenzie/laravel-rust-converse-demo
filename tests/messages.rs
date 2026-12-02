use app::jobs::GenerateThumbnail;
use app::models::{Attachment, Channel, Message, User, Workspace};
use laravel::http::client::Attachment as Upload;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::{queue, storage};

async fn member_channel() -> laravel::Result<(User, Workspace, Channel)> {
    let user = User::factory().create().await?;
    let workspace = Workspace::factory().owned_by(&user).create().await?;
    let channel = workspace.channels().first_or_fail().await?;

    Ok((user, workspace, channel))
}

fn messages_url(workspace: &Workspace, channel: &Channel) -> String {
    format!("/workspaces/{}/channels/{}/messages", workspace.slug, channel.id)
}

#[laravel::test]
async fn members_can_post_messages_with_files_and_images_get_a_queued_thumbnail(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let queue = queue::fake();
    let (user, workspace, channel) = member_channel().await?;

    app.post(messages_url(&workspace, &channel))
        .acting_as(&user)
        .form([("body", "Here's the mockup and the spec")])
        .attach("files[]", Upload::fake_image("mockup.png", 1200, 800))
        .attach("files[]", Upload::from_data(b"%PDF-1.4\n".to_vec(), "spec.pdf"))
        .await
        .assert_redirect();

    let message = channel.messages().first_or_fail().await?;
    assert_eq!(message.user_id, user.id);
    assert_eq!(message.body, "Here's the mockup and the spec");

    let attachments = message.attachments().order_by(Attachment::id).get().await?;
    let [image, pdf] = <[Attachment; 2]>::try_from(attachments).expect("two attachments");
    assert_eq!(image.name, "mockup.png");
    assert_eq!(image.content_type.as_deref(), Some("image/png"));
    assert_eq!(pdf.content_type.as_deref(), Some("application/pdf"));
    disk.assert_exists(&image.path).await;
    disk.assert_exists(&pdf.path).await;

    queue.assert_pushed_times::<GenerateThumbnail>(1);
    queue.assert_pushed_where::<GenerateThumbnail>(|job| job.attachment.id == image.id);

    Ok(())
}

#[laravel::test]
async fn a_message_needs_text_or_a_file_and_outsiders_cannot_post(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let (user, workspace, channel) = member_channel().await?;
    let url = messages_url(&workspace, &channel);

    app.post(&url)
        .acting_as(&user)
        .form([("body", "   ")])
        .await
        .assert_invalid(&["body"]);

    app.post(&url)
        .acting_as(&User::factory().create().await?)
        .form([("body", "let me in")])
        .await
        .assert_status(404);

    assert_eq!(channel.messages().count().await?, 0);

    app.post(&url)
        .acting_as(&user)
        .form([("body", "Just text, no files")])
        .await
        .assert_valid(&["body", "files"]);

    assert_eq!(channel.messages().count().await?, 1);

    Ok(())
}

#[laravel::test]
async fn the_thumbnail_job_shrinks_the_image_onto_the_disk(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let mut original = std::io::Cursor::new(Vec::new());
    image::RgbImage::new(1600, 900)
        .write_to(&mut original, image::ImageFormat::Png)
        .expect("encode png");
    disk.put("attachments/photo.png", original.into_inner()).await?;
    let attachment = create!(Attachment::factory() {
        name: "photo.png",
        path: "attachments/photo.png",
        content_type: "image/png",
    })
    .await?;

    app.job(GenerateThumbnail {
        attachment: attachment.clone(),
    })
    .await
    .assert_succeeded();

    let attachment = Attachment::find_or_fail(attachment.id).await?;
    let path = attachment.thumbnail_path.expect("thumbnail path");
    let thumbnail = image::load_from_memory(&disk.get(&path).await?).expect("a png");
    assert_eq!((thumbnail.width(), thumbnail.height()), (480, 270));

    Ok(())
}

#[laravel::test]
async fn only_workspace_members_can_open_attachments(app: Application) -> laravel::Result<()> {
    let disk = storage::fake("local")?;
    let (user, _, channel) = member_channel().await?;
    let message = Message::factory().for_(Message::channel, &channel).create().await?;
    let attachment = Attachment::factory()
        .for_(Attachment::message, &message)
        .create()
        .await?;
    disk.put(&attachment.path, b"%PDF-1.4\n".as_slice()).await?;
    let url = format!("/attachments/{}", attachment.id);

    app.get(&url).acting_as(&user).await.assert_ok();
    app.get(format!("{url}/thumbnail"))
        .acting_as(&user)
        .await
        .assert_status(404);
    app.get(&url)
        .acting_as(&User::factory().create().await?)
        .await
        .assert_status(404);

    Ok(())
}
