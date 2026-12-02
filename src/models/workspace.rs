use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, join_row, joined, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Channel, Invitation, User};

#[model(route_key = "slug")]
pub struct Workspace {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub slug: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "owner_id")]
    pub owner: BelongsTo<User>,
    #[has_many]
    pub channels: HasMany<Channel>,
    #[has_many]
    pub invitations: HasMany<Invitation>,
    #[belongs_to_many]
    pub members: BelongsToMany<User, Membership>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    Owner,
    Member,
}

#[join_row(table = "user_workspace")]
pub struct Membership {
    pub role: Role,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Workspace {
    pub async fn has_member(&self, user: &User) -> laravel::Result<bool> {
        self.members().query().filter(User::id.eq(user.id)).exists().await
    }
}

pub struct WorkspacePolicy;

#[policy]
impl WorkspacePolicy {
    pub async fn view(user: &User, workspace: &Workspace) -> laravel::Result<Access> {
        if workspace.has_member(user).await? {
            Ok(Access::allow())
        } else {
            Ok(Access::deny_as_not_found())
        }
    }

    pub async fn add_member(user: &User, workspace: &Workspace) -> laravel::Result<Access> {
        if !workspace.has_member(user).await? {
            return Ok(Access::deny_as_not_found());
        }

        if workspace.owner_id == user.id {
            Ok(Access::allow())
        } else {
            Ok(Access::deny("Only the workspace owner can add members."))
        }
    }
}

#[factory(Workspace)]
pub struct WorkspaceFactory;

impl WorkspaceFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Workspace> {
        let name = fake.unique().company();

        create!(Workspace {
            owner: User::factory(),
            slug: name.slug(),
            name,
            channels: [Channel {
                name: "general",
                topic: "Announcements and anything everyone should see"
            }],
        })
    }

    /// Gives the workspace `owner` and makes them its first member, as creating one in the app does.
    #[must_use]
    pub fn owned_by(self, owner: &User) -> Self {
        self.for_(Workspace::owner, owner.clone()).has(
            Workspace::members,
            ([owner.clone()], joined!(Membership { role: Role::Owner })),
        )
    }

    #[must_use]
    pub fn with_members(self, members: &[User]) -> Self {
        self.has(
            Workspace::members,
            (members.to_vec(), joined!(Membership { role: Role::Member })),
        )
    }
}
