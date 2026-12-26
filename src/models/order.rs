use laravel::auth::policy;
use laravel::model::{BelongsTo, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::{Product, User};

#[model]
pub struct Order {
    pub id: u64,
    pub user_id: u64,
    pub product_id: u64,
    pub quantity: i64,
    pub total: Decimal,
    #[default]
    pub status: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[belongs_to]
    pub product: BelongsTo<Product>,
}

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    pub fn view(user: &User, order: &Order) -> bool {
        user.id == order.user_id
    }
}
