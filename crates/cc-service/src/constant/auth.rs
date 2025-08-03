use serde::{Deserialize, Serialize};
use serde_repr::{Deserialize_repr, Serialize_repr};

#[repr(u16)]
#[derive(Serialize_repr, Deserialize_repr, Debug)]
pub enum UserRegisterResultCode {
    Success = 200,
    IncorrectOrNotFound = 404,
    Other = 500,
}
#[repr(u16)]
#[derive(Serialize_repr, Deserialize_repr, Debug)]
pub enum UserLoginResultCode {
    Success = 200,
    IncorrectOrNotFound = 404,
    Other = 500,
}
#[derive(Debug, Serialize, Deserialize)]
pub enum UserListResultCode {
    Success =  200,
    NoUsersFound = 404,
    InternalError = 500,
}