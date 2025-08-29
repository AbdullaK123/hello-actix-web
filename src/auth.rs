use argon2::{
    password_hash::{
        rand_core::OsRng,
        PasswordHasher,
        PasswordVerifier,
        SaltString,
        PasswordHash,
        Error
    },
    Argon2
};
use chrono::{Duration, Utc};
use jsonwebtoken::{
    encode,
    Header,
    EncodingKey
};
use crate::config::get_settings;
use uuid::Uuid;
use crate::schemas::Claims;

pub fn create_jwt(user_id: Uuid) -> Result<String, jsonwebtoken::errors::Error> {
    let settings = get_settings().unwrap();
    let expiration = Utc::now()
        .checked_add_signed(Duration::hours(settings.jwt_expire_time as i64))
        .expect("Time went backwards")
        .timestamp() as usize;
    let claims = Claims {
        exp: expiration,
        sub: user_id.to_string(),
        iat: Utc::now().timestamp() as usize,
    };
    encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(settings.secret_key.as_bytes())
    )
}


pub fn hash_password(password: &str) -> Result<String, Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(
        password.as_bytes(),
        &salt
    )?;
    Ok(password_hash.to_string())
}

pub fn verify_password(password: &str, password_hash: &str) -> Result<bool, Error> {
    let parsed_hash = PasswordHash::new(password_hash)?;
    let argon2 = Argon2::default();
    match argon2.verify_password(password.as_bytes(), &parsed_hash) {
        Ok(()) => Ok(true),
        Err(Error::Password) => Ok(false),
        Err(_) => Ok(false)
    }
}