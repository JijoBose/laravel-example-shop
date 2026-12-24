use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

use crate::models::Order;

#[model]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub slug: String,
    pub description: Option<String>,
    pub price: Decimal,
    #[default]
    pub stock: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub orders: HasMany<Order>,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        let name = format!("{} {}", fake.unique().word(), fake.word());

        create!(Product {
            slug: name.replace(' ', "-").to_lowercase(),
            name,
            description: Some(fake.paragraph()),
            price: Decimal::from(fake.number(500..5000)),
        })
    }
}
