use laravel::db::seeder;
use laravel::model::create;

use crate::models::{Product, User};

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Product::factory().count(20).create().await?;

    Ok(())
}
