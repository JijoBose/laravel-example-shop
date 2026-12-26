use laravel::mail;
use laravel::queue::{Queueable, job};

use crate::mail::OrderPlaced;
use crate::models::Order;

#[derive(Queueable)]
pub struct SendOrderConfirmation {
    pub order: Order,
}

#[job]
impl SendOrderConfirmation {
    async fn handle(self) -> laravel::Result<()> {
        let mut order = self.order;
        order.load(Order::user).await?;

        mail::to(&order.user).send(OrderPlaced::new(&order)).await?;

        tracing::info!(order.id = order.id, "Order confirmation sent");

        Ok(())
    }
}
