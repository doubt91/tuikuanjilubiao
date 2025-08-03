use chrono::NaiveDateTime;
use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};

// ---------- 退款信息扩展表模型 ----------
#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize)]
#[diesel(table_name = crate::schema::payment_refund_info)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct PaymentRefundInfo {
    pub id: i64,
    pub refund_id: i64, // 关联payment_refund表的id
    pub user_id: i64,   // 用户ID
    pub order_amount: i32, // 原订单金额
    pub refund_fee: i32,   // 退款手续费
    pub actual_refund_amount: i32, // 实际退款金额
    pub payment_method: String, // 支付方式
    pub refund_channel: String, // 退款渠道
    pub operator_id: Option<i64>, // 操作员ID
    pub remark: Option<String>, // 备注
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::payment_refund_info)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct NewPaymentRefundInfo {
    pub refund_id: i64,
    pub user_id: i64,
    pub order_amount: i32,
    pub refund_fee: i32,
    pub actual_refund_amount: i32,
    pub payment_method: String,
    pub refund_channel: String,
    pub operator_id: Option<i64>,
    pub remark: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

// ---------- 退款信息DTO ----------
#[derive(Deserialize)]
pub struct CreateRefundInfoDTO {
    pub refund_id: i64,
    pub user_id: i64,
    pub order_amount: i32,
    pub refund_fee: i32,
    pub payment_method: String,
    pub refund_channel: String,
    pub operator_id: Option<i64>,
    pub remark: Option<String>,
}

// ---------- 退款信息VO ----------
#[derive(Serialize)]
pub struct RefundInfoVO {
    pub id: i64,
    pub refund_id: i64,
    pub user_id: i64,
    pub order_amount: i32,
    pub refund_fee: i32,
    pub actual_refund_amount: i32,
    pub payment_method: String,
    pub refund_channel: String,
    pub operator_id: Option<i64>,
    pub remark: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
} 