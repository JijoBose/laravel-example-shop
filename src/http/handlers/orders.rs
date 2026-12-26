use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::SendOrderConfirmation;
use crate::models::{Order, OrderPolicy, Product, User};

pub async fn create() -> laravel::Result<Page> {
    let products = Product::query().order_by(Product::name).get().await?;

    Ok(inertia::render("Orders/Create", props! { products }))
}

#[laravel::input(fills = Order)]
#[validate(authenticated)]
pub struct NewOrder {
    #[validate(required, exists(Product::id))]
    pub product_id: u64,
    #[validate(required, min_value(1), max_value(10))]
    pub quantity: i64,
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(input): Valid<NewOrder>,
) -> laravel::Result<Redirect> {
    let product = Product::find_or_fail(input.product_id).await?;
    let total = product.price.clone() * laravel::numeric::Decimal::from(input.quantity);

    let order = create!(Order {
        user: &user,
        product: &product,
        quantity: input.quantity,
        total,
    })
    .await?;

    SendOrderConfirmation { order: order.clone() }.dispatch().await?;

    Ok(redirect!(index).with("status", format!("Order {} placed", order.id)))
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let orders = Order::query()
        .with(Order::product)
        .filter(Order::user_id.eq(user.id))
        .latest(Order::created_at)
        .get()
        .await?;

    Ok(inertia::render("Orders/Index", props! { orders }))
}

pub async fn show(Authenticated(user): Authenticated<User>, mut order: Order) -> laravel::Result<Page> {
    user.authorize(OrderPolicy::view, &order).await?;

    order.load(Order::product).await?;

    Ok(inertia::render("Orders/Show", props! { order }))
}
