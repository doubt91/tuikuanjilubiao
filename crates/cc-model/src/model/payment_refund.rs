use chrono::{DateTime, NaiveDateTime, Utc};
use diesel::{Insertable, Queryable, Selectable};
use serde::{Deserialize, Serialize};

#[derive(Queryable, Selectable, Insertable, Serialize, Deserialize)]
#[diesel(table_name = crate::schema::payment_refund)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct PaymentRefund {
    pub id: i64,
    pub order_id: i64,
    pub refund_no: String,
    pub amount: i32,
    pub status: String,
    pub reason: Option<String>,
    pub channel_refund_no: Option<String>,
    pub created_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}

#[derive(Insertable)]
#[diesel(table_name = crate::schema::payment_refund)]
#[diesel(check_for_backend(diesel::mysql::Mysql))]
pub struct NewPaymentRefund {
    pub order_id: i64,
    pub refund_no: String,
    pub amount: i32,
    pub status: String,
    pub reason: Option<String>,
    pub channel_refund_no: Option<String>,
    pub created_at: NaiveDateTime,
}

#[derive(Deserialize)]
pub struct CreateRefundDTO {
    pub order_id: i64,
    pub amount: i32,
    pub reason: Option<String>,
}

#[derive(Serialize)]
pub struct RefundListVO {
    pub id: i64,
    pub order_id: i64,
    pub refund_no: String,
    pub amount: i32,
    pub status: String,
    pub reason: Option<String>,
    pub channel_refund_no: Option<String>,
    pub created_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct RefundDetailVO {
    pub id: i64,
    pub order_id: i64,
    pub refund_no: String,
    pub amount: i32,
    pub status: String,
    pub reason: Option<String>,
    pub channel_refund_no: Option<String>,
    pub created_at: NaiveDateTime,
    pub completed_at: Option<NaiveDateTime>,
}

#[derive(Serialize)]
pub struct RefundListResponseVO {
    pub items: Vec<RefundListVO>,
    pub total: i64,
    pub page_num: i64,
    pub page_size: i64,
} 