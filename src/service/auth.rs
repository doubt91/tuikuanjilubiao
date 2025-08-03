    use crate::jwt::generate_user_jwt;
    use crate::DbPool;
    use actix::ActorTryFutureExt;
    use actix::fut::result;
    use actix_web::{get, post, put, HttpResponse};
    use actix_web::web::{Data, Json};
    use actix_web::{error, web, Responder};
    use serde::Deserialize;
    use serde_json::json;
    use cc_service::constant::auth::UserLoginResultCode;
    use cc_service::dto::user::{PasswordLoginDTO, RegisterUserDTO, UpdateUserDTO, UserUpdateRequest};
    use cc_service::service::auth::{register_user,  user_login_password, UserWithPermissionsVO};
    use cc_service::vo::GeneralResponse;

    #[post("/auth/register")]
    pub async fn auth_register(dto: Json<RegisterUserDTO>,
                           pool: Data<DbPool>,) -> actix_web::Result<impl Responder> {
        let result = web::block(move || {
            let mut conn = pool.get().expect("couldn't get db connection from pool");
            register_user(&mut conn, dto.into_inner())
        }).await.map_err(error::ErrorInternalServerError)?;
        match result {
            Ok(result) => Ok(Json(result)),
            Err(e) => Err(error::ErrorInternalServerError(e)),
        }
    }
    
    #[post("/auth/login/password")]
    pub async fn auth_login_password(dto: Json<PasswordLoginDTO>, 
                                     pool: Data<DbPool>,) -> actix_web::Result<impl Responder> {
        let result = web::block(move || {
            let mut conn = pool.get().expect("couldn't get db connection from pool");
            user_login_password(&mut conn, dto.into_inner())
        }).await.map_err(error::ErrorInternalServerError)?;
        match result {
            Ok(mut result) => {
                match result.code {
                    UserLoginResultCode::Success => {
                        match generate_user_jwt(serde_json::to_string(&result.data)?) {
                            Ok(jwt) => {
                                Ok(Json(GeneralResponse {
                                    data: Some(jwt),
                                    code: 200,
                                    msg: "".to_string(),
                                }))
                            }
                            Err(_) => {
                                Ok(Json(GeneralResponse {
                                    data: None,
                                    code: 500,
                                    msg: "".to_string(),
                                }))
                            }
                        }
                    }
                    UserLoginResultCode::IncorrectOrNotFound => {
                        Ok(Json(GeneralResponse {
                            data: None,
                            code: 404,
                            msg: "".to_string(),
                        }))
                    }
                    UserLoginResultCode::Other => {
                        Ok(Json(GeneralResponse {
                            data: None,
                            code: 500,
                            msg: "".to_string(),
                        }))
                    }
                }
            },
            Err(e) => Err(error::ErrorInternalServerError(e)),
        }
    }
    #[derive(Deserialize)]
    pub struct PaginationParams {
        pub page_num: Option<i64>,
        pub page_size: Option<i64>,
    }

    