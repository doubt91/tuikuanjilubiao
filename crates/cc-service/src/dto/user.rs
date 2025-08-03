use cc_model::model::user::user_info::{NewUser, UpdateUser, UserInfo};
use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct RegisterUserDTO {
    pub username: String,
    pub password: String,
}
impl Into<NewUser> for RegisterUserDTO {
    fn into(self) -> NewUser {
        NewUser {
            username: self.username,
            password: self.password,
            created_at: Utc::now().naive_utc(),
  
        }
    }
}
#[derive(Serialize, Deserialize, Debug)]
pub struct PasswordLoginDTO {
    pub username: String,
    pub password: String,
}

// #[derive(Serialize, Deserialize, Debug)]
// pub struct UserDTO {
//     pub username: String,
//     pub nickname: String,
//     pub email: Option<String>,
//     pub mobile: Option<String>,
//     pub password: String,
// }
// impl From<NewUser> for UserDTO {
//     fn from(user: NewUser) -> Self {
//         UserDTO {
//             username: user.username,
//             nickname: user.nickname,
//             email: user.email,
//             mobile: user.mobile,
//             password: user.password,
//         }
//     }
// }
impl From<UserInfo> for RegisterUserDTO {
    fn from(user_info: UserInfo) -> Self {
        RegisterUserDTO {
            username: user_info.username,
            password: user_info.password,
        }
    }
}
#[derive(Serialize, Deserialize)]
pub struct UpdateUserDTO {
    pub username: String,
}
impl From<UpdateUserDTO> for UpdateUser {
    fn from(dto: UpdateUserDTO) -> Self {
        UpdateUser {
            username: dto.username
        }
    }
}
#[derive(Debug, Deserialize)]
pub struct UserUpdateRequest {

    pub user_id: i64,
    
    pub username: String,
    // 使用权限名称数组
}
#[derive(Deserialize)]
pub struct UserUpdateRequests {
    pub id: i64,
    pub username: String,
    pub nickname: String,
    pub email: Option<String>,
    pub mobile: Option<String>,
    pub permissions: Vec<PermissionDTO>,
}

#[derive(Deserialize)]
pub struct PermissionDTO {
    pub name: String,
}

