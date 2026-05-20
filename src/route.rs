use std::sync::{Arc, Mutex};

use actix_web::{HttpResponse, Responder, delete, get, post, web::{Data, Json}};

use crate::{orderbook::Orderbook, types::{CreateOrder, DeleteOrder}};



#[post("/order")]
pub async fn create_order(
    orderbook: Data<Arc<Mutex<Orderbook>>>,
    order: Json<CreateOrder>,
) -> impl Responder {
    let mut locked_orderbook = orderbook.lock().unwrap();
    locked_orderbook.create_order(order.0);
    HttpResponse::Ok().json(&*locked_orderbook)
}

#[get("/depth")]
pub async fn get_depth(orderbook:Data<Arc<Mutex<Orderbook>>>)->impl Responder{
    let locked_orderbook = orderbook.lock().unwrap();
    let depth = locked_orderbook.get_depth();
    HttpResponse::Ok().json(depth)
}

#[delete("/order")]
pub async fn delete_order(orderbook:Data<Arc<Mutex<Orderbook>>>,order:Json<DeleteOrder>)-> impl Responder{
    let mut locked_orderbook = orderbook.lock().unwrap();
    locked_orderbook.delete_order(order.0);
    HttpResponse::Ok().json(&*locked_orderbook)
}