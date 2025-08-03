mod jwt;

mod middleware;
mod utils;
mod service;
use std::{env, io};
use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use actix_web::middleware::from_fn;
use diesel::{r2d2, MysqlConnection};
use dotenvy::dotenv;
use log::info;
use crate::service::auth::{auth_login_password, auth_register};
use crate::service::payment_refund::{
    create_refund, get_refunds_paginated, delete_refund
};
use crate::middleware::jwt::check_jwt_middleware;

pub type DbPool = r2d2::Pool<r2d2::ConnectionManager<MysqlConnection>>;

#[actix_web::main]
async fn main() -> io::Result<()> {
    dotenv().ok();
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("info"));
    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let cors_addr = env::var("WEB_CORS_ORIGIN").ok().or(Some("http://127.0.0.1:5173".to_string())).unwrap();
    if let Some(host_start) = database_url.find("@") {
        let host_and_db = &database_url[host_start + 1..];
        info!("连接数据库: {}", host_and_db);
    } else {
        info!("连接数据库");
    }
    let manager = r2d2::ConnectionManager::<MysqlConnection>::new(database_url);
    let pool = r2d2::Pool::builder()
        .build(manager)
        .expect("database URL should be valid path to SQLite DB file");
    info!("数据库已连接上");

    // start HTTP server on port 8080
    HttpServer::new(move || {
        let cors = Cors::default()
            .allowed_origin(cors_addr.as_str())
            .supports_credentials()
            .allowed_methods(vec!["GET", "POST",  "PUT", "DELETE"])
            .allowed_headers(vec![http::header::AUTHORIZATION, http::header::ACCEPT])
            .allowed_header(http::header::CONTENT_TYPE)
            .max_age(3600);
        App::new()
            .app_data(web::Data::new(pool.clone()))
            .wrap(cors)
            .wrap(from_fn(check_jwt_middleware))
            .service(auth_register)
            .service(auth_login_password)
            .service(create_refund)
            .service(get_refunds_paginated)
            .service(delete_refund)
    })
        .bind("127.0.0.1:8080")?
        .run()
        .await
}
