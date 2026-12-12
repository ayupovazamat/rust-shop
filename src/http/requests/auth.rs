// src/http/requests/auth.rs
use laravel::prelude::*;

#[laravel::input]
#[validate(anyone)]
pub struct RegisterRequest {
    #[validate(required, min_length(2))]
    pub name: String,
    #[validate(required, email)]
    pub email: String,
    #[validate(required, min_length(6))]
    pub password: String,
}

#[laravel::input]
#[validate(anyone)]
pub struct LoginRequest {
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: String,
}