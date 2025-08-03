use actix_web::body::MessageBody;
use actix_web::dev::{ServiceRequest, ServiceResponse};
use actix_web::error::{Error, ErrorUnauthorized};
use actix_web::middleware::Next;
use http::Method;
use log::debug;
use crate::jwt::validate_jwt;

    pub async fn check_jwt_middleware(
        req: ServiceRequest,
        next: Next<impl MessageBody + 'static>,
    ) -> Result<ServiceResponse<impl MessageBody>, Error> {
        // ✅ 放行 OPTIONS 请求（用于 CORS 预检）
        if req.method() == &Method::OPTIONS {
            debug!("OPTIONS preflight request received, skipping JWT check.");
            return next.call(req).await;
        }
        // 预检查路径模式
        if let Some(pattern) = req.match_pattern() {
            // 跳过登录和注册的验证
            if pattern.matches("/auth/login").count() > 0 || pattern.matches("/auth/register").count() > 0 {
                debug!("Call: {:?}, skipping JWT check...", pattern);
                return next.call(req).await;
            }

            debug!("Call: {:?}, performing JWT check...", pattern);

            // 获取Authorization头信息
            let auth_header = req.headers()
                .get("Authorization")
                .ok_or_else(|| {
                    debug!("Missing Authorization header");
                    ErrorUnauthorized("Unauthorized")
                })?;

            // 转换header值为字符串
            let token_str = auth_header.to_str().map_err(|e| {
                debug!("Invalid Authorization header format: {}", e);
                ErrorUnauthorized("Unauthorized")
            })?;

            // 验证JWT令牌
            validate_jwt(token_str).map_err(|e| {
                debug!("JWT validation failed: {}", e);
                ErrorUnauthorized("Unauthorized")
            })?;

            // 验证通过，继续处理请求
            next.call(req).await
        } else {
            // 没有匹配路径模式时继续处理
            next.call(req).await
        }
    }