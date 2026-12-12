use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model,HasMany};
use laravel::time::Timestamp;

use crate::models::OauthProvider;

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: String,                    // Отображаемое имя (из OAuth или при регистрации)
    pub email: Option<String>,           // Email (может быть null, если вход только через VK/Telegram)
    pub phone: Option<String>,           // Телефон (nullable)
    pub avatar: Option<String>,          // URL аватара из OAuth
    
    pub email_verified_at: Option<Timestamp>,
    
    #[serde(skip)]
    pub password: Option<PasswordHash>,  // null, если регистрация через OAuth
    
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    // Один пользователь может иметь несколько способов входа
    #[has_many]
    pub oauth_providers: HasMany<OauthProvider>,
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

    pub fn unverified(self) -> Self {
        self.state(|user, _| user.email_verified_at(None::<Timestamp>))
    }
}
