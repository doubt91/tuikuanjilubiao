use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct UserLoginResultVO {
    pub id: i64,
    pub username: String,
}
#[derive(Serialize)]
pub struct UserWithPermissionsVO {
    #[serde(skip_deserializing)]
    pub id: i64,
    pub username: String,
    pub nickname: String,
    pub email: Option<String>,
    pub mobile: Option<String>,
    pub permissions: Vec<PermissionDetailVO>,
}

#[derive(Serialize)]
pub struct PermissionDetailVO {
    pub name: String,
}
