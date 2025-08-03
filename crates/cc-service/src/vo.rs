use serde::{Deserialize, Serialize};

pub mod user;


#[derive(Serialize, Deserialize, Debug)]
pub struct GeneralResponse<T, C> {
    pub data: Option<T>,
    pub code: C,
    pub msg: String,
}
#[derive(Serialize, Deserialize)]
pub struct GeneralResponses<T, C> {
    pub data: Option<T>,
    pub total: i64,
    pub pageNum: i64,
    pub pageSize: i64,
    pub code: C,
    pub msg: String,
}
