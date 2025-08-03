use std::io::{ErrorKind};
use anyhow::{anyhow, Error};
use diesel::{MysqlConnection, QueryResult};
use log::{error, info};
use chrono::{Utc, TimeZone, FixedOffset};
use cc_model::model::payment_refund::{
    PaymentRefund, NewPaymentRefund, CreateRefundDTO,
    RefundListVO, RefundDetailVO, RefundListResponseVO
};
use cc_model::repository::payment_refund::{
    create_refund, find_all_refunds_paginated, 
    soft_delete_refund, generate_refund_no, find_refund_by_refund_no
};
use crate::vo::{GeneralResponse, GeneralResponses};

// 退款结果码枚举
#[derive(Debug, Clone, Copy)]
pub enum RefundResultCode {
    Success = 200,
    NotFound = 404,
    InvalidRequest = 400,
    InternalError = 500,
    RefundAlreadyExists = 409,
}

impl std::fmt::Display for RefundResultCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RefundResultCode::Success => write!(f, "成功"),
            RefundResultCode::NotFound => write!(f, "退款记录不存在"),
            RefundResultCode::InvalidRequest => write!(f, "请求参数错误"),
            RefundResultCode::InternalError => write!(f, "服务器内部错误"),
            RefundResultCode::RefundAlreadyExists => write!(f, "退款记录已存在"),
        }
    }
}

// ---------- 1. 创建退款记录 ----------
pub fn create_refund_service(
    conn: &mut MysqlConnection,
    dto: CreateRefundDTO,
) -> Result<GeneralResponse<RefundDetailVO, RefundResultCode>, Error> {
    // 生成退款单号
    let refund_no = generate_refund_no();
    
    // 构造新的退款记录
    let new_refund = NewPaymentRefund {
        order_id: dto.order_id,
        refund_no: refund_no.clone(),
        amount: dto.amount,
        status: "处理中".to_string(), // 创建时状态为处理中
        reason: dto.reason,
        channel_refund_no: None,
        created_at: {
            // 获取当前UTC时间，然后转换为北京时间（UTC+8）
            let utc_now = Utc::now();
            let beijing_offset = FixedOffset::east_opt(8 * 3600).unwrap(); // UTC+8
            let beijing_time = utc_now.with_timezone(&beijing_offset);
            beijing_time.naive_local()
        },
    };
    
    match create_refund(conn, new_refund) {
        Ok(_) => {
            info!("退款记录创建成功: {}", refund_no);
            
            // 查询刚创建的记录
            match find_all_refunds_paginated(conn, 1, 1) {
                Ok((refunds, _)) => {
                    if let Some(refund) = refunds.first() {
                        let detail_vo = RefundDetailVO {
                            id: refund.id,
                            order_id: refund.order_id,
                            refund_no: refund.refund_no.clone(),
                            amount: refund.amount,
                            status: refund.status.clone(),
                            reason: refund.reason.clone(),
                            channel_refund_no: refund.channel_refund_no.clone(),
                            created_at: refund.created_at,
                            completed_at: refund.completed_at,
                        };
                        
                        Ok(GeneralResponse {
                            data: Some(detail_vo),
                            code: RefundResultCode::Success,
                            msg: "退款记录创建成功".to_string(),
                        })
                    } else {
                        error!("退款记录创建后查询失败: {}", refund_no);
                        Err(Error::new(std::io::Error::new(ErrorKind::Other, "退款记录创建后查询失败")))
                    }
                }
                Err(e) => {
                    error!("查询刚创建的退款记录失败: {}", e);
                    Err(Error::new(std::io::Error::new(ErrorKind::Other, "查询退款记录失败")))
                }
            }
        }
        Err(e) => {
            error!("创建退款记录失败: {}", e);
            Err(Error::new(std::io::Error::new(ErrorKind::Other, "创建退款记录失败")))
        }
    }
}

// ---------- 2. 分页查询所有退款记录（包括已删除的） ----------
pub fn get_refunds_paginated_service(
    conn: &mut MysqlConnection,
    page_num: i64,
    page_size: i64,
) -> Result<GeneralResponse<RefundListResponseVO, RefundResultCode>, Error> {
    match find_all_refunds_paginated(conn, page_num, page_size) {
        Ok((refunds, total)) => {
            let list_vo: Vec<RefundListVO> = refunds.into_iter().map(|refund| RefundListVO {
                id: refund.id,
                order_id: refund.order_id,
                refund_no: refund.refund_no,
                amount: refund.amount,
                status: refund.status,
                reason: refund.reason,
                channel_refund_no: refund.channel_refund_no,
                created_at: refund.created_at,
                completed_at: refund.completed_at,
            }).collect();
            
            let response_vo = RefundListResponseVO {
                items: list_vo,
                total,
                page_num,
                page_size,
            };
            
            Ok(GeneralResponse {
                data: Some(response_vo),
                code: RefundResultCode::Success,
                msg: "查询成功".to_string(),
            })
        }
        Err(e) => {
            error!("分页查询退款记录失败: {}", e);
            Err(Error::new(std::io::Error::new(ErrorKind::Other, "分页查询退款记录失败")))
        }
    }
}

// ---------- 3. 逻辑删除退款记录（软删除） ----------
pub fn delete_refund_service(
    conn: &mut MysqlConnection,
    refund_no_str: String,
) -> Result<GeneralResponse<i32, RefundResultCode>, Error> {
    // 先根据退款单号查找记录
    match find_refund_by_refund_no(conn, refund_no_str.clone()) {
        Ok(Some(refund)) => {
            match soft_delete_refund(conn, refund.id) {
                Ok(_) => {
                    info!("退款记录删除成功: {}", refund_no_str);
                    Ok(GeneralResponse {
                        data: Some(1),
                        code: RefundResultCode::Success,
                        msg: "删除成功".to_string(),
                    })
                }
                Err(e) => {
                    error!("删除退款记录失败: {}", e);
                    Err(Error::new(std::io::Error::new(ErrorKind::Other, "删除退款记录失败")))
                }
            }
        }
        Ok(None) => {
            Ok(GeneralResponse {
                data: None,
                code: RefundResultCode::NotFound,
                msg: "退款记录不存在".to_string(),
            })
        }
        Err(e) => {
            error!("查询退款记录失败: {}", e);
            Err(Error::new(std::io::Error::new(ErrorKind::Other, "查询退款记录失败")))
        }
    }
} 