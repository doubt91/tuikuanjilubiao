use std::env;
use log::{info, warn};
use ring::{aead, rand};
use ring::rand::SecureRandom;
use ring::aead::{Nonce, UnboundKey, Aad, LessSafeKey};
fn get_aead_key() -> Result<UnboundKey, ring::error::Unspecified> {
    let rng = rand::SystemRandom::new();
    let env = env::var("AES_GCM_KEY");
    let mut key_bytes = [0u8; 32]; // AES-256-GCM 需要 32 字节密钥
    // 优先从环境变量读取，如果不符合再使用随机生成的
    if let Ok(env_str) = env {
        if env_str.len() == 32 {
            key_bytes.copy_from_slice(&env_str.as_bytes());
        } else {
            warn!("AES_GCM_KEY environment variable length is not 32 byte long, using random...");
            rng.fill(&mut key_bytes)?;
            unsafe {
                env::set_var("AES_GCM_KEY", String::from_utf8(key_bytes.clone().as_slice().to_vec()).unwrap());
            }
            warn!("plz set this value as AES_GCM_KEY environment variable: {}", String::from_utf8(key_bytes.clone().as_slice().to_vec()).unwrap());
        }
    } else {
        warn!("AES_GCM_KEY environment variable not provided, using random...");
        rng.fill(&mut key_bytes)?;
        unsafe {
            env::set_var("AES_GCM_KEY", String::from_utf8(key_bytes.clone().as_slice().to_vec()).unwrap());
        }
        warn!("plz set this value as AES_GCM_KEY environment variable: {}", String::from_utf8(key_bytes.clone().as_slice().to_vec()).unwrap());
    }
    Ok(aead::UnboundKey::new(&aead::AES_256_GCM, &key_bytes)?)
}

fn encrypt_data_utils(
    key: &LessSafeKey,
    data: &mut Vec<u8>,
) -> Result<Vec<u8>, ring::error::Unspecified> {

    let rng = rand::SystemRandom::new();
    let mut nonce_bytes = [0u8; 12]; // AES-256-GCM 的 Nonce 长度
    rng.fill(&mut nonce_bytes)?;
    let nonce = Nonce::assume_unique_for_key(nonce_bytes);

    // 预留空间用于认证标签（16 字节）
    data.extend_from_slice(&[0u8; 16]);

    key.seal_in_place_append_tag(nonce, Aad::empty(), data)?;

    // 将 Nonce 和密文合并返回（Nonce || 密文+标签）
    let mut result = nonce_bytes.to_vec();
    result.extend_from_slice(data);
    Ok(result)
}

fn decrypt_data_utils(
    key: &LessSafeKey,
    mut data: Vec<u8>,
) -> Result<Vec<u8>, ring::error::Unspecified> {
    // 分离 Nonce（前 12 字节）和密文
    let (nonce_bytes, ciphertext) = data.split_at_mut(12);
    let nonce = Nonce::try_assume_unique_for_key(nonce_bytes)?;

    let decrypted_data = key.open_in_place(nonce, Aad::empty(), ciphertext)?;
    Ok(decrypted_data.to_vec())
}
pub(crate) fn encrypt_data(mut data: Vec<u8>,) -> Result<String, ring::error::Unspecified> {
    let unbound_key = get_aead_key()?;
    let key = LessSafeKey::new(unbound_key);
    let encrypted_data = encrypt_data_utils(&key, &mut data)?;
    Ok(String::from_utf8(encrypted_data).map_err(|_|ring::error::Unspecified)?)
}

pub(crate) fn decrypt_data(
    data: Vec<u8>,
) -> Result<String, ring::error::Unspecified> {
    let unbound_key = get_aead_key()?;
    let key = LessSafeKey::new(unbound_key);
    Ok(String::from_utf8(decrypt_data_utils(&key, data)?).map_err(|_|ring::error::Unspecified)?)
}