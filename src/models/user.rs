use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub created_at: Option<Timestamp>,
    pub updated_at: Option<Timestamp>,
    /// 0 = user, 1 = admin, 10 = super admin (see [`Role`]).
    #[default]
    pub admin: i32,
}

/// The values the `admin` column holds, kept as plain numbers for compatibility with the
/// existing database and frontend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    User = 0,
    Admin = 1,
    SuperAdmin = 10,
}

impl User {
    /// Any non-zero level could see the admin panel in the PHP app (`Auth::user()->admin`).
    pub fn is_admin(&self) -> bool {
        self.admin != Role::User as i32
    }

    pub fn is_super_admin(&self) -> bool {
        self.admin == Role::SuperAdmin as i32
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
}
