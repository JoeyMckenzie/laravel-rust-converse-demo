use std::io::Cursor;

use image::{ImageFormat, Rgb, RgbImage};
use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;
use laravel::storage;
use laravel::time::Dates;

use crate::jobs::GenerateThumbnail;
use crate::models::{Channel, ChannelRead, Message, User, Workspace};

const CHATTER: [&str; 16] = [
    "Morning all! Coffee machine on 3 is fixed.",
    "Deploy is green, shipping the release notes in a bit.",
    "Can someone take a look at my PR before lunch?",
    "Left a few comments, mostly nits. Looks great overall.",
    "Customer on the Globex account is asking about SSO again.",
    "Adding that to the roadmap doc for next quarter.",
    "Reminder: retro is at 3pm today.",
    "Does anyone know why the staging queue is backed up?",
    "Restarted the worker, it's draining now.",
    "New mockups for onboarding are up, feedback welcome!",
    "Love the new empty states 👏",
    "Heads up, I'm out Friday.",
    "Who broke the build? 😅",
    "Me. Fixing it now, sorry!",
    "Lunch order going in at 12:15, reply here if you want in.",
    "That bug from yesterday was a missing index. Fixed.",
];

/// Channels the test user hasn't caught up on, so the demo opens with unread badges.
const BEHIND_ON: [&str; 2] = ["engineering", "random"];

/// Fills each Converse Demo channel with an afternoon of chatter, and every other channel with a
/// few lines, then attaches a mockup and a spec so the thumbnail job has work to do.
#[seeder]
pub async fn messages() -> laravel::Result<()> {
    super::workspaces().await?;

    for workspace in Workspace::all().await? {
        let members = workspace.members().query().get().await?;
        let lines = if workspace.slug == "converse-demo" { 14 } else { 4 };

        for channel in workspace.channels().get().await? {
            chatter(&channel, &members, lines).await?;
        }
    }

    attach_samples().await?;
    catch_up_the_test_user().await
}

async fn chatter(channel: &Channel, members: &[User], lines: usize) -> laravel::Result<()> {
    let start = laravel::now().minus(1.day());

    Message::factory()
        .count(lines)
        .for_(Message::channel, channel)
        .recycle(members)
        .sequence(move |message, fake, index| {
            let minutes = i64::try_from(index).unwrap_or_default() * 23 + fake.number(0..=9);
            message
                .body(*fake.pick(&CHATTER))
                .created_at(start.plus(minutes.minutes()))
        })
        .insert()
        .await?;

    Ok(())
}

async fn attach_samples() -> laravel::Result<()> {
    let workspace = Workspace::first_where(Workspace::slug.eq("converse-demo"))
        .await?
        .expect("the demo workspace was seeded");
    let design = workspace
        .channels()
        .filter(Channel::name.eq("design"))
        .first_or_fail()
        .await?;
    let engineering = workspace
        .channels()
        .filter(Channel::name.eq("engineering"))
        .first_or_fail()
        .await?;
    let author = workspace.owner().first_or_fail().await?;

    let mockup = create!(design.messages() { user: &author, body: "Here's the latest onboarding mockup." }).await?;
    storage::put("attachments/samples/onboarding.png", gradient()?).await?;
    let attachment = create!(mockup.attachments() {
        name: "onboarding.png",
        path: "attachments/samples/onboarding.png",
        content_type: "image/png",
        size: i64::try_from(storage::size("attachments/samples/onboarding.png").await?)?,
    })
    .await?;
    GenerateThumbnail { attachment }.dispatch().await?;

    let spec = b"%PDF-1.4\n% A placeholder spec for the Converse demo.\n";
    let note = create!(engineering.messages() { user: &author, body: "Spec for the attachments work." }).await?;
    storage::put("attachments/samples/attachments-spec.pdf", spec.as_slice()).await?;
    create!(note.attachments() {
        name: "attachments-spec.pdf",
        path: "attachments/samples/attachments-spec.pdf",
        content_type: "application/pdf",
        size: i64::try_from(spec.len())?,
    })
    .await?;

    Ok(())
}

fn gradient() -> image::ImageResult<Vec<u8>> {
    let image = RgbImage::from_fn(1280, 800, |x, y| {
        let red = u8::try_from(x * 255 / 1280).unwrap_or(u8::MAX);
        let green = u8::try_from(y * 255 / 800).unwrap_or(u8::MAX);
        Rgb([red, green, 200])
    });
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, ImageFormat::Png)?;

    Ok(png.into_inner())
}

async fn catch_up_the_test_user() -> laravel::Result<()> {
    let tester = User::first_where(User::email.eq("test@example.com"))
        .await?
        .expect("the test user was seeded");

    for workspace in tester.workspaces().query().get().await? {
        for channel in workspace.channels().get().await? {
            let behind = workspace.slug == "converse-demo" && BEHIND_ON.contains(&channel.name.as_str());
            let seen: Vec<i64> = channel
                .messages()
                .order_by(Message::id.desc())
                .offset(if behind { 4 } else { 0 })
                .limit(1)
                .pluck(Message::id)
                .await?;

            if let Some(&last_read) = seen.first() {
                ChannelRead::record(&tester, &channel, last_read).await?;
            }
        }
    }

    Ok(())
}
