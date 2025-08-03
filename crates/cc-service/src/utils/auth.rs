use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{Error, SaltString};
use argon2::{password_hash, Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;

///
/// 生成密码加密数据的方法
pub fn generate_password(password: Vec<u8>) -> Result<String, password_hash::Error> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let password_hash = argon2.hash_password(password.as_slice(), &salt)?.to_string();
    Ok(BASE64_STANDARD.encode(password_hash.to_string()))
}
pub fn verify_password(password_hash: String, password: Vec<u8>) -> Result<bool, Error> {
    let parsed_hash = PasswordHash::new(&password_hash)?;
    Ok(Argon2::default().verify_password(password.as_slice(), &parsed_hash).is_ok())
}
#[test]
pub fn test_generate_password() -> () {
    let password = "test password".to_string().into_bytes();
    let password_hash = generate_password(password.clone()).unwrap();
    println!("{:?}", password_hash);
    let temp = String::from_utf8(BASE64_STANDARD.decode(password_hash).unwrap()).unwrap();
    let parsed_hash = PasswordHash::new(temp.as_str() ).unwrap();
    println!("{:?}", parsed_hash);
    assert!(Argon2::default().verify_password(password.as_slice(), &parsed_hash).is_ok());
}