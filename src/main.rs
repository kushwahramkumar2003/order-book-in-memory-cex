use std::sync::{Arc, Mutex};

use actix_web::{web::{self, Data}, App, HttpServer, Responder};

use crate::orderbook::Orderbook;

pub mod route;
pub mod types;
pub mod orderbook;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let orderbook = Arc::new(Mutex::new(Orderbook::default()));

    HttpServer::new(move || {
        App::new()
            .app_data(Data::new(orderbook.clone()))
            .service(route::create_order)
            .service(route::delete_order)
            .service(route::get_depth)
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
