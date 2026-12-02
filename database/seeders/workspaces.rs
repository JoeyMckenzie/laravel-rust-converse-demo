use laravel::db::seeder;

use super::users::CAST;
use crate::models::{Channel, User, Workspace};

const CONVERSE_CHANNELS: [(&str, &str); 5] = [
    ("random", "Water-cooler chat, links, and pets"),
    ("engineering", "Builds, deploys, and code review"),
    ("design", "Mockups and design critique"),
    ("product", "Roadmap and customer feedback"),
    ("support", "Questions from customers that need an answer"),
];

#[seeder]
pub async fn workspaces() -> laravel::Result<()> {
    super::users().await?;

    let (cast, crowd): (Vec<User>, Vec<User>) = User::query()
        .filter(User::email_verified_at.is_not_null())
        .order_by(User::id)
        .get()
        .await?
        .into_iter()
        .partition(|user| CAST.iter().any(|(_, email)| *email == user.email));
    let [tester, ada, grace, alan, katherine] = <[User; 5]>::try_from(cast).expect("the cast was seeded");

    Workspace::factory()
        .owned_by(&tester)
        .with_members(&[ada.clone(), grace.clone(), alan.clone(), katherine.clone()])
        .with_members(&crowd[..10])
        .has(
            Workspace::channels,
            Channel::factory()
                .count(CONVERSE_CHANNELS.len())
                .sequence(|channel, _, index| {
                    let (name, topic) = CONVERSE_CHANNELS[index];
                    channel.name(name).topic(topic)
                }),
        )
        .create()
        .name("Converse Demo")
        .slug("converse-demo")
        .await?;

    Workspace::factory()
        .owned_by(&grace)
        .with_members(&[tester, ada, alan.clone()])
        .has(Workspace::channels, Channel::factory().count(2))
        .create()
        .name("Analytical Engine Society")
        .slug("analytical-engine-society")
        .await?;

    Workspace::factory()
        .owned_by(&alan)
        .with_members(&[katherine])
        .create()
        .name("Bletchley Park")
        .slug("bletchley-park")
        .await?;

    for team in crowd.chunks(5) {
        let (owner, members) = team.split_first().expect("chunks are never empty");

        Workspace::factory()
            .owned_by(owner)
            .with_members(members)
            .has(Workspace::channels, Channel::factory().count(3))
            .create()
            .await?;
    }

    Ok(())
}
