pub mod user;

pub struct TableSearchDTO<T> {
    pub index: i32,
    pub size: i32,
    pub total: i64,
    pub query: T,
}