use laravel::mail::Mailable;

use crate::models::Order;

#[derive(Mailable)]
#[mail(subject = "Thanks for order #{order_id}")]
pub struct OrderPlaced {
    pub order_id: u64,
    pub quantity: i64,
    pub total: String,
}

impl OrderPlaced {
    pub fn new(order: &Order) -> Self {
        Self {
            order_id: order.id,
            quantity: order.quantity,
            total: order.total.to_string(),
        }
    }
}
