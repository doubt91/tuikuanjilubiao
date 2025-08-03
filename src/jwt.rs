use std::ops::Add;
use anyhow::Error;
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    aud: String,         // Optional. Audience
    exp: usize,          // Required (validate_exp defaults to true in validation). Expiration time (as UTC timestamp)
    iat: usize,          // Optional. Issued at (as UTC timestamp)
    iss: String,         // Optional. Issuer
    nbf: usize,          // Optional. Not Before (as UTC timestamp)
    sub: String,         // Optional. Subject (whom token refers to)
}

pub fn generate_user_jwt(user: String) -> Result<String, Error> {
    encode_jwt(Claims{
        aud: "".to_string(),
        exp: chrono::Utc::now().add(chrono::Duration::days(1)).timestamp() as usize,
        iat: chrono::Utc::now().timestamp() as usize,
        iss: "Elaina SAMA Nanoda~".to_string(),
        nbf: 0,
        sub: user,
    })
}

fn encode_jwt(my_claims: Claims) -> Result<String, Error> {
    let token = encode(&Header::new(Algorithm::RS256), &my_claims, &EncodingKey::from_rsa_pem(include_bytes!("../cryptos/dev_jwt_private.pem"))?)?;
    Ok(token)
}

pub fn validate_jwt(token: &str) -> Result<Claims, Error> {
    // 配置验证参数
    let mut validation = Validation::new(Algorithm::RS256);
    // 设置需要验证的字段
    validation.validate_exp = true;   // 验证过期时间（默认启用）
    validation.set_issuer(&["Elaina SAMA Nanoda~"]);  // 更简洁的签发者设置方式
    validation.leeway = 5;                            // 允许5秒时钟偏差
    validation.validate_aud = false; // 暂时不验证aud
    // 加载公钥（与私钥配对的）
    let public_key = DecodingKey::from_rsa_pem(include_bytes!("../cryptos/dev_jwt_public.key"))?;

    // 解码并验证令牌
    let token_data = decode::<Claims>(token, &public_key, &validation)?;
    
    Ok(token_data.claims)
}