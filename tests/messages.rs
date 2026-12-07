use app::events::{MessageCreated, MessageDeleted, MessageUpdated, UnreadCountsChanged};
use app::jobs::GenerateThumbnail;
use app::models::{Attachment, Channel, Membership, Message, Role, User, Workspace};
use laravel::http::client::Attachment as Upload;
use laravel::model::{create, joined};
use laravel::testing::prelude::*;
use laravel::{broadcast, queue, storage};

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
async fn posting_and_uploading_are_throttled_per_user(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;
    let _queue = queue::fake();
    let (user, workspace, channel) = member_channel().await?;
    let url = messages_url(&workspace, &channel);
    let upload = || Upload::from_data(b"notes".to_vec(), "notes.txt");

    for _ in 0..10 {
        app.post(&url)
            .acting_as(&user)
            .attach("files[]", upload())
            .await
            .assert_redirect();
    }
    app.post(&url)
        .acting_as(&user)
        .attach("files[]", upload())
        .await
        .assert_status(429)
        .assert_header("retry-after", "6");

    // The refused upload still counted as a post, so 19 more reach the limit of 30.
    for _ in 0..19 {
        app.post(&url)
            .acting_as(&user)
            .form([("body", "still chatting")])
            .await
            .assert_redirect();
    }
    app.post(&url)
        .acting_as(&user)
        .form([("body", "one too many")])
        .await
        .assert_status(429);
    assert_eq!(channel.messages().count().await?, 29);

    let teammate = member_of(&workspace).await?;
    app.post(&url)
        .acting_as(&teammate)
        .attach("files[]", upload())
        .await
        .assert_redirect();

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

#[laravel::test]
async fn a_posted_message_reaches_the_channel_live_and_refreshes_other_members_unread_counts(
    app: Application,
) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let (author, workspace, channel) = member_channel().await?;
    let reader = User::factory().create().await?;
    workspace
        .members()
        .attach((&reader, joined!(Membership { role: Role::Member })))
        .await?;

    app.post(messages_url(&workspace, &channel))
        .acting_as(&author)
        .header("X-Socket-ID", "123.456")
        .form([("body", "Standup moved to 10")])
        .await
        .assert_redirect();

    let channel_name = format!("private-channels.{}", channel.id);
    broadcasts.assert_broadcasted_where::<MessageCreated>(|event| {
        event.channels == [channel_name.as_str()]
            && event.payload["message"]["body"] == "Standup moved to 10"
            && event.payload["message"]["user"]["name"] == author.name.as_str()
            && event.payload.get("channel_id").is_none()
            && event.socket.as_deref() == Some("123.456")
    });
    broadcasts.assert_broadcasted_times::<UnreadCountsChanged>(1);
    let reader_channel = format!("private-users.{}", reader.id);
    broadcasts.assert_broadcasted_where::<UnreadCountsChanged>(|event| event.channels == [reader_channel.as_str()]);

    Ok(())
}

#[laravel::test]
async fn channels_open_on_their_newest_page_or_in_history_at_a_message(app: Application) -> laravel::Result<()> {
    let (user, workspace, channel) = member_channel().await?;
    let ids: Vec<i64> = Message::factory()
        .for_(Message::channel, &channel)
        .for_(Message::user, &user)
        .count(60)
        .create()
        .await?
        .iter()
        .map(|message| message.id)
        .collect();
    let url = format!("/workspaces/{}/channels/{}", workspace.slug, channel.id);

    app.get(&url)
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("history", false)
        .has_count("messages.data", 30)
        .equals("messages.data.0.id", ids[59])
        .equals("messages.data.29.id", ids[30]);

    app.get(format!("{url}?message={}", ids[57]))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("history", false)
        .equals("highlight", ids[57])
        .equals("messages.data.0.id", ids[59]);

    app.get(format!("{url}?message={}", ids[10]))
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("history", true)
        .equals("highlight", ids[10])
        .has_count("messages.data", 13)
        .equals("messages.data.0.id", ids[12])
        .equals("messages.data.12.id", ids[0]);

    Ok(())
}

async fn member_of(workspace: &Workspace) -> laravel::Result<User> {
    let member = User::factory().create().await?;
    workspace
        .members()
        .attach((&member, joined!(Membership { role: Role::Member })))
        .await?;

    Ok(member)
}

fn message_url(workspace: &Workspace, channel: &Channel, message: &Message) -> String {
    format!("{}/{}", messages_url(workspace, channel), message.id)
}

#[laravel::test]
async fn only_authors_edit_their_messages_and_the_edit_reaches_the_channel_live(
    app: Application,
) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let (owner, workspace, channel) = member_channel().await?;
    let author = member_of(&workspace).await?;
    let message = create!(Message::factory() { channel: &channel, user: &author, body: "Standup at 10" }).await?;
    let url = message_url(&workspace, &channel, &message);

    app.patch(&url)
        .acting_as(&owner)
        .form([("body", "Standup cancelled")])
        .await
        .assert_forbidden();
    app.patch(&url)
        .acting_as(&User::factory().create().await?)
        .form([("body", "Standup cancelled")])
        .await
        .assert_not_found();
    app.patch(&url)
        .acting_as(&author)
        .form([("body", "")])
        .await
        .assert_invalid(&["body"]);
    assert!(Message::find_or_fail(message.id).await?.edited_at.is_none());
    broadcasts.assert_nothing_broadcasted();

    app.patch(&url)
        .acting_as(&author)
        .form([("body", "Standup at 11")])
        .await
        .assert_redirect();

    let edited = Message::find_or_fail(message.id).await?;
    assert_eq!(edited.body, "Standup at 11");
    assert!(edited.edited_at.is_some());
    let channel_name = format!("private-channels.{}", channel.id);
    broadcasts.assert_broadcasted_where::<MessageUpdated>(|event| {
        event.channels == [channel_name.as_str()]
            && event.payload["message"]["body"] == "Standup at 11"
            && event.payload["message"]["edited_at"].is_string()
            && event.payload["message"]["reactions"] == json!([])
    });

    Ok(())
}

#[laravel::test]
async fn authors_and_the_workspace_owner_delete_messages_and_their_files(app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let disk = storage::fake("local")?;
    let (owner, workspace, channel) = member_channel().await?;
    let author = member_of(&workspace).await?;
    let bystander = member_of(&workspace).await?;
    let message = create!(Message::factory() { channel: &channel, user: &author }).await?;
    let attachment = Attachment::factory()
        .for_(Attachment::message, &message)
        .create()
        .await?;
    disk.put(&attachment.path, b"%PDF-1.4\n".as_slice()).await?;
    let own = create!(Message::factory() { channel: &channel, user: &author }).await?;

    app.delete(message_url(&workspace, &channel, &message))
        .acting_as(&bystander)
        .await
        .assert_forbidden();
    app.assert_model_exists(&message).await;

    app.delete(message_url(&workspace, &channel, &message))
        .acting_as(&owner)
        .await
        .assert_redirect();
    app.assert_model_missing(&message).await;
    app.assert_model_missing(&attachment).await;
    disk.assert_missing(&attachment.path).await;
    let channel_name = format!("private-channels.{}", channel.id);
    broadcasts.assert_broadcasted_where::<MessageDeleted>(|event| {
        event.channels == [channel_name.as_str()] && event.payload == json!({ "message_id": message.id })
    });

    app.delete(message_url(&workspace, &channel, &own))
        .acting_as(&author)
        .await
        .assert_redirect();
    app.assert_model_missing(&own).await;

    Ok(())
}
