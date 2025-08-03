use chrono::Utc;
use diesel::dsl::count_star;
use diesel::prelude::*;
use crate::model::user::user_info::{NewUser, UserInfo, UpdateUser};
use crate::schema::users::dsl::*;          // ← 改表名
use crate::schema::users::{deleted_at, id, username}; // ← 只保留用到的列

// ---------- 1. 根据用户名（唯一）查找 ----------
pub fn find_user_by_username(
    conn: &mut MysqlConnection,
    a_username: String,
) -> QueryResult<Option<UserInfo>> {
    users
        .filter(username.eq(a_username).and(deleted_at.is_null()))
        .select(UserInfo::as_select())
        .first(conn)
        .optional()
}

// ---------- 2. 分页查询未删除用户 ----------
pub fn find_all_active_users_paginated(
    conn: &mut MysqlConnection,
    page_num: i64,
    page_size: i64,
) -> QueryResult<(Vec<UserInfo>, i64)> {
    // 1. 总数
    let total = users
        .filter(deleted_at.is_null())
        .select(count_star())
        .first::<i64>(conn)?;

    // 2. 分页数据
    let items = users
        .filter(deleted_at.is_null())
        .select(UserInfo::as_select())
        .order(id.asc())
        .limit(page_size)
        .offset((page_num - 1) * page_size)
        .load::<UserInfo>(conn)?;

    Ok((items, total))
}

// ---------- 3. 创建新用户 ----------
pub fn create_new_user(
    conn: &mut MysqlConnection,
    data: NewUser,
) -> QueryResult<usize> {
    conn.transaction(|conn| {
        diesel::insert_into(users)
            .values(&data)
            .execute(conn)
    })
}

// ---------- 5. 根据 ID 查询 ----------
pub fn find_user_by_id(
    conn: &mut MysqlConnection,
    user_id: i64,
) -> QueryResult<Option<UserInfo>> {
    users
        .filter(id.eq(user_id).and(deleted_at.is_null()))
        .select(UserInfo::as_select())
        .first(conn)
        .optional()
}
pub fn find_user_by_credentials(
    conn: &mut MysqlConnection,
    a_username: String,
) -> QueryResult<Option<UserInfo>> {
    use crate::schema::users::dsl::*;

    users
        .filter(username.eq(a_username).and(deleted_at.is_null()))
        .select(UserInfo::as_select())
        .first(conn)
        .optional()
}