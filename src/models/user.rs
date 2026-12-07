use laravel::auth::{Authenticatable, MustVerifyEmail, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::notification::ReceivesMail;
use laravel::time::Timestamp;

use crate::models::{Membership, Workspace};

#[model]
#[derive(Authenticatable, MustVerifyEmail)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[default]
    #[serde(skip)]
    pub mention_emails: bool,
    #[default]
    #[serde(skip)]
    pub digest_emails: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to_many]
    pub workspaces: BelongsToMany<Workspace, Membership>,
}

impl User {
    /// The name others use to @mention this user: their email address before the `@`.
    #[must_use]
    pub fn handle(&self) -> String {
        self.email.split('@').next().unwrap_or_default().to_lowercase()
    }
}

impl ReceivesMail for User {
    fn mail_address(&self) -> Option<Address> {
        Some(self.into())
    }
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
        })
    }

    #[must_use]
    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
