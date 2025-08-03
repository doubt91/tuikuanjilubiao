use chrono::Utc;
use diesel::dsl::count_star;
use diesel::prelude::*;
use crate::model::payment_refund::{PaymentRefund, NewPaymentRefund};
use crate::schema::payment_refund::dsl::*;
use rand::Rng;

// ---------- 1. 创建退款记录 ----------
pub fn create_refund(
    conn: &mut MysqlConnection,
    data: NewPaymentRefund,
) -> QueryResult<usize> {
    diesel::insert_into(payment_refund)
        .values(&data)
        .execute(conn)
}

// ---------- 2. 分页查询所有退款记录（包括已删除的） ----------
pub fn find_all_refunds_paginated(
    conn: &mut MysqlConnection,
    page_num: i64,
    page_size: i64,
) -> QueryResult<(Vec<PaymentRefund>, i64)> {
    // 1. 总数（包括已删除的）
    let total = payment_refund
        .select(count_star())
        .first::<i64>(conn)?;

    // 2. 分页数据（包括已删除的）
    let items = payment_refund
        .select(PaymentRefund::as_select())
        .order(created_at.desc())
        .limit(page_size)
        .offset((page_num - 1) * page_size)
        .load::<PaymentRefund>(conn)?;

    Ok((items, total))
}

// ---------- 3. 逻辑删除退款记录（软删除） ----------
pub fn soft_delete_refund(
    conn: &mut MysqlConnection,
    refund_id: i64,
) -> QueryResult<usize> {
    diesel::update(payment_refund)
        .filter(id.eq(refund_id))
        .set(status.eq("delete"))
        .execute(conn)
}

// ---------- 4. 生成退款单号 ----------
pub fn generate_refund_no() -> String {
    let now = Utc::now();
    let timestamp = now.timestamp();
    let mut rng = rand::thread_rng();
    let random_part = rng.random_range(0..10000);
    format!("RF{}{:04}", timestamp, random_part)
} 