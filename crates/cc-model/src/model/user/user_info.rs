use chrono::{DateTime, NaiveDateTime, Utc};
use diesel::{Insertable, Queryable, Selectable};
use serde::Deserialize;

#[derive(Queryable, Selectable, Insertable)]
#[diesel(table_name = crate::schema::users)] // 注意：已改为 users
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct UserInfo {
    pub id: i64,
    pub username: String,
    pub password: String,
    pub created_at: NaiveDateTime,
    pub deleted_at: Option<NaiveDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::users)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct NewUser {
    pub username: String,
    pub password: String,
    pub created_at: NaiveDateTime,
}

#[derive(Deserialize)]
pub struct UpdateUser {
    pub username: String,
    // 若允许修改密码，可再增加 password: String
}