use chrono::{Utc, TimeZone, FixedOffset};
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

// ---------- 2. 根据退款单号查找记录 ----------
pub fn find_refund_by_refund_no(
    conn: &mut MysqlConnection,
    refund_no_str: String,
) -> QueryResult<Option<PaymentRefund>> {
    payment_refund
        .filter(refund_no.eq(refund_no_str))
        .select(PaymentRefund::as_select())
        .first(conn)
        .optional()
}

// ---------- 3. 分页查询所有退款记录（包括已删除的） ----------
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

// ---------- 4. 逻辑删除退款记录（软删除） ----------
pub fn soft_delete_refund(
    conn: &mut MysqlConnection,
    refund_id: i64,
) -> QueryResult<usize> {
    diesel::update(payment_refund)
        .filter(id.eq(refund_id))
        .set(status.eq("删除"))
        .execute(conn)
}

// ---------- 5. 生成退款单号 ----------
pub fn generate_refund_no() -> String {
    // 使用北京时间生成时间戳
    let utc_now = Utc::now();
    let beijing_offset = FixedOffset::east_opt(8 * 3600).unwrap(); // UTC+8
    let beijing_time = utc_now.with_timezone(&beijing_offset);
    let timestamp = beijing_time.timestamp();
    let mut rng = rand::thread_rng();
    let random_part = rng.random_range(0..10000);
    format!("RF{}{:04}", timestamp, random_part)
} 