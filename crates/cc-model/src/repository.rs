use anyhow::Error;
use diesel::QueryResult;
use diesel::sql_types::{BigInt, Unsigned};
pub mod user;
pub mod payment_refund;


pub type PageQueryResult<T> = Result<PageResult<T>, Error>;
pub struct PageResult<T> {
    pub results: QueryResult<T>,
    pub index: i64,
    pub size: i64,
    pub total: i64,
}

diesel::define_sql_function! {
    fn bitwise_and(a: Unsigned<BigInt>, b: Unsigned<BigInt>) -> Unsigned<BigInt>;
}