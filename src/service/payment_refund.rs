use actix_web::{web, HttpResponse};
use serde::{Deserialize, Serialize};
use cc_service::service::payment_refund::{
    create_refund_service, get_refunds_paginated_service, delete_refund_service, RefundResultCode
};
use cc_model::model::payment_refund::CreateRefundDTO;
use crate::DbPool;

// ---------- 1. 创建退款记录接口 ----------
#[actix_web::post("/api/v1/refund/create")]
pub async fn create_refund(
    pool: web::Data<DbPool>,
    dto: web::Json<CreateRefundDTO>,
) -> HttpResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "数据库连接失败",
                "data": null
            }));
        }
    };

    match create_refund_service(&mut conn, dto.into_inner()) {
        Ok(response) => {
            HttpResponse::Ok().json(serde_json::json!({
                "code": response.code as i32,
                "msg": response.msg,
                "data": response.data
            }))
        }
        Err(_) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "创建退款记录失败",
                "data": null
            }))
        }
    }
}

// ---------- 2. 分页查询所有退款记录接口 ----------
#[derive(Deserialize)]
pub struct PaginationQuery {
    page_num: Option<i64>,
    page_size: Option<i64>,
}

#[actix_web::get("/api/v1/refund/list")]
pub async fn get_refunds_paginated(
    pool: web::Data<DbPool>,
    query: web::Query<PaginationQuery>,
) -> HttpResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "数据库连接失败",
                "data": null
            }));
        }
    };

    let page_num = query.page_num.unwrap_or(1);
    let page_size = query.page_size.unwrap_or(10);

    match get_refunds_paginated_service(&mut conn, page_num, page_size) {
        Ok(response) => {
            HttpResponse::Ok().json(serde_json::json!({
                "code": response.code as i32,
                "msg": response.msg,
                "data": response.data
            }))
        }
        Err(_) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "分页查询退款记录失败",
                "data": null
            }))
        }
    }
}

// ---------- 3. 删除退款记录接口（软删除） ----------
#[derive(Deserialize)]
pub struct DeleteRefundDTO {
    pub refund_no: String,
}

#[actix_web::post("/api/v1/refund/delete")]
pub async fn delete_refund(
    pool: web::Data<DbPool>,
    dto: web::Json<DeleteRefundDTO>,
) -> HttpResponse {
    let mut conn = match pool.get() {
        Ok(conn) => conn,
        Err(_) => {
            return HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "数据库连接失败",
                "data": null
            }));
        }
    };

    match delete_refund_service(&mut conn, dto.into_inner().refund_no) {
        Ok(response) => {
            HttpResponse::Ok().json(serde_json::json!({
                "code": response.code as i32,
                "msg": response.msg,
                "data": response.data
            }))
        }
        Err(_) => {
            HttpResponse::InternalServerError().json(serde_json::json!({
                "code": 500,
                "msg": "删除退款记录失败",
                "data": null
            }))
        }
    }
} 