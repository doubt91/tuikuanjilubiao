use serde::{Deserialize, Serialize};

// ---------- 创建退款记录DTO ----------
#[derive(Deserialize)]
pub struct CreateRefundDTO {
    pub order_id: i64,
    pub amount: i32,
    pub reason: Option<String>,
}

// ---------- 分页查询DTO ----------
#[derive(Deserialize)]
pub struct PaginationQueryDTO {
    pub page_num: Option<i64>,
    pub page_size: Option<i64>,
}

// ---------- 退款状态更新DTO ----------
#[derive(Deserialize)]
pub struct UpdateRefundStatusDTO {
    pub status: String,
    pub channel_refund_no: Option<String>,
    pub completed_at: Option<chrono::NaiveDateTime>,
}

// ---------- 退款查询条件DTO ----------
#[derive(Deserialize)]
pub struct RefundQueryDTO {
    pub order_id: Option<i64>,
    pub refund_no: Option<String>,
    pub status: Option<String>,
    pub start_date: Option<chrono::NaiveDateTime>,
    pub end_date: Option<chrono::NaiveDateTime>,
}

// ---------- 退款信息创建DTO ----------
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