pub mod user_info;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct UserInfo {
    /// 用户ID
    pub id: i64,
    /// 用户名
    pub username: String,
    /// 昵称
    pub nickname: String,
    /// 用户手机号
    pub mobile: Option<String>,
    /// 用户邮箱
    pub email: String,
    /// 用户密码（哈希后）
    pub password: String,
    /// 用户密码盐
    pub salt: String,
    pub create_time: DateTime<Utc>,
    pub update_time: Option<DateTime<Utc>>,
    pub delete_time: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize, Serialize)]
#[allow(non_snake_case)]
pub struct UserDepartment {
    /// 记录ID
    pub id: i64,
    /// 用户ID
    pub user_id: i64,
    /// 部门ID
    pub department_id: i64,
    pub create_time: Option<chrono::DateTime<chrono::Utc>>,
    pub update_time: Option<chrono::DateTime<chrono::Utc>>,
    pub delete_time: Option<chrono::DateTime<chrono::Utc>>,
}
