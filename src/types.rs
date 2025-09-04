use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateOrder{
    pub price:f64,
    pub quantity:f64,
    pub user_id:String,
    pub side:Side
}

#[derive(Debug,Serialize,Deserialize,Clone)]
pub enum Side {
    Buy,
    Sell
}

#[derive(Serialize,Deserialize,Debug,Clone)]
pub struct DeleteOrder{
    pub order_id:String,
    pub user_id:String
}

#[derive(Serialize,Deserialize,Debug,Clone)]
pub struct CreateOrderResponse{
    pub order_id:String,
    pub filled_quantity:f64,
    pub remaining_quantity:f64,
    pub average_price:f64
}

#[derive(Debug,Serialize,Deserialize)]
pub struct DeleteOrderResponse{
    pub success:bool,
    pub remaining_quantity:f64,
    pub filled_quantity:f64,
    pub average_price:f64
}