    use std::io::{ErrorKind};
    use anyhow::{anyhow, Error};
    use argon2::{Argon2, PasswordHash, PasswordVerifier};
    use base64::Engine;
    use base64::prelude::BASE64_STANDARD;
    use diesel::{MysqlConnection, QueryResult};
    use log::{error, info, warn};
    use serde::{Deserialize, Serialize};
    use cc_model::model::user::user_info::UpdateUser;
    use cc_model::model::user::UserInfo;
    use cc_model::repository::user::user_info::{create_new_user, find_user_by_credentials, find_all_active_users_paginated, find_user_by_id};
    use crate::constant::auth::{UserLoginResultCode, UserRegisterResultCode,UserListResultCode};
    use crate::dto::user::{PasswordLoginDTO, RegisterUserDTO, UpdateUserDTO};
    use crate::utils::auth::generate_password;
    use crate::vo::{GeneralResponse,GeneralResponses};
    use crate::vo::user::UserLoginResultVO;
    
    
        pub fn register_user(conn: &mut MysqlConnection, mut dto: RegisterUserDTO) -> Result<GeneralResponse<i32, UserRegisterResultCode>, Error> {
            match generate_password(dto.password.into_bytes()) {
                Ok(result) => {
                    dto.password = result;
                }
                Err(_) => {
                    return Err(Error::new(std::io::Error::new(ErrorKind::Other, "Error generating password")));
                }
            }
            match create_new_user(conn, dto.into()) {
                Ok(result) => {
                    Ok(GeneralResponse {
                        data: Some(result as i32),
                        code: UserRegisterResultCode::Success,
                        msg: "".to_string(),
                    })
                }
                Err(error) => {
                    error!("register user error: {}", error);
                    Err(Error::new(std::io::Error::new(ErrorKind::Other, "Error generating password")))
                }
            }
        }
    pub fn user_login_password(conn: &mut MysqlConnection,
                               mut dto: PasswordLoginDTO) -> Result<GeneralResponse<UserLoginResultVO, UserLoginResultCode>, Error> {
        match find_user_by_credentials(conn, dto.username) {
            Ok(info) => {
                if let Some(user_info) = info {
                    let temp = String::from_utf8(BASE64_STANDARD.decode(user_info.password)?)?;
                    let parsed_hash = PasswordHash::new(temp.as_str() )?;
                    if Argon2::default().verify_password(&dto.password.into_bytes(), &parsed_hash).is_ok() {
                        return Ok(GeneralResponse {
                            data: Some(UserLoginResultVO {
                                id: user_info.id,
                                username: user_info.username,
                            }),
                            code: UserLoginResultCode::Success,
                            msg: "".to_string(),
                        });
                    }
                    return Ok(GeneralResponse {
                        data: None,
                        code: UserLoginResultCode::IncorrectOrNotFound,
                        msg: "".to_string(),
                    });
                }
                Ok(GeneralResponse {
                    data: None,
                    code: UserLoginResultCode::IncorrectOrNotFound,
                    msg: "".to_string(),
                })
            }
            Err(error) => {
                error!("Unexpected Login Error: {}", error);
                Err(Error::new(std::io::Error::new(ErrorKind::Other, "INTERNAL SERVER ERROR")))
            }
        }
    }
    // pub fn get_all_active_users(
    //     conn: &mut MysqlConnection,
    // ) -> Result<GeneralResponse<Vec<RegisterUserDTO>, UserListResultCode>, Error> {
    //     match find_all_active_users_paginated(conn) {
    //         Ok(users) => {
    //             if users.is_empty() {
    //                 return Ok(GeneralResponse {
    //                     data: None,
    //                     code: UserListResultCode::NoUsersFound,
    //                     msg: "未找到活跃用户".to_string(),
    //                 });
    //             }
    // 
    //             let dtos: Vec<RegisterUserDTO> = users.into_iter().map(|u| RegisterUserDTO::from(u)).collect();
    // 
    // 
    //             Ok(GeneralResponse {
    //                 data: Some(dtos),
    //                 code: UserListResultCode::Success,
    //                 msg: "成功获取用户列表".to_string(),
    //             })
    //         }
    //         Err(e) => {
    //             error!("Failed to fetch active users: {}", e);
    //             Err(Error::new(std::io::Error::new(ErrorKind::Other, "INTERNAL SERVER ERROR")))
    //         }
    //     }
    // }
    #[derive(Serialize, Deserialize)]
    pub struct UserWithPermissionsVO {
        #[serde(skip_deserializing)]
        pub id: i64,
        pub username: String,
        pub nickname: String,
        pub email: Option<String>,
        pub mobile: Option<String>,
        pub permissions: Vec<PermissionDetailVO>,
    }
    #[derive(Serialize, Deserialize)]
    pub struct PermissionDetailVO {
        pub name: String,
    }
    
    
    // pub fn update_user_with_permissions(
    //     conn: &mut MysqlConnection,
    //     user_vo: UserWithPermissionsVO,
    // ) -> Result<GeneralResponse<UserWithPermissionsVO, UserListResultCode>, Error> {
    //     let user_id = user_vo.id;
    // 
    //     // Step 1: 更新用户基本信息
    //     let update_dto = UpdateUserDTO {
    //         username: "".to_string(),
    //         nickname: user_vo.nickname.clone(),
    //         email: user_vo.email.clone(),
    //         mobile: user_vo.mobile.clone(),
    //     };
    // 
    //     match update_user_by_id(conn, user_id, UpdateUser::from(update_dto)) {
    //         Ok(_) => {}
    //         Err(e) => {
    //             error!("Failed to update user info: {}", e);
    //             return Err(Error::new(std::io::Error::new(
    //                 std::io::ErrorKind::Other,
    //                 "INTERNAL SERVER ERROR",
    //             )));
    //         }
    //     }
    // 
    //     // Step 2: 提取权限名称对应的 ID 并更新权限映射
    //     let mut permission_ids = Vec::new();
    // 
    //     for perm in &user_vo.permissions {
    //         if let Ok(Some(permission_info)) = find_by_name(conn, perm.name.clone()) {
    //             permission_ids.push(permission_info.id);
    //         } else {
    //             warn!("Permission not found: {}", perm.name);
    //         }
    //     }
    // 
    //     match replace_permissions_for_user(conn, user_id, permission_ids) {
    //         Ok(()) => {
    //             info!("用户 {} 的权限已成功更新", user_id);
    //         }
    //         Err(e) => {
    //             error!("Failed to update permissions for user {}: {}", user_id, e);
    //             return Err(Error::new(std::io::Error::new(
    //                 std::io::ErrorKind::Other,
    //                 "INTERNAL SERVER ERROR",
    //             )));
    //         }
    //     }


        // // Step 3: 查询更新后的用户及权限信息
        // match get_updated_user_with_permissions(conn, user_id)? {
        //     Some(updated_user) => Ok(GeneralResponse {
        //         data: Some(updated_user),
        //         code: UserListResultCode::Success,
        //         msg: "用户及权限更新成功".to_string(),
        //     }),
        //     None => Ok(GeneralResponse {
        //         data: None,
        //         code: UserListResultCode::NoUsersFound,
        //         msg: "未找到用户".to_string(),
        //     }),
        // }
    

    
    

    
    


