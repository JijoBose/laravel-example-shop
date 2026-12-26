use app::models::Product;
use laravel::cache;
use laravel::testing::prelude::*;

#[laravel::test]
async fn product_index_caches_the_product_total(app: Application) -> laravel::Result<()> {
    Product::factory().create().await?;
    Product::factory().create().await?;

    app.get("/products")
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("total", 2);

    assert!(cache::has("products:count").await?);

    Product::factory().create().await?;

    app.get("/products")
        .await
        .assert_inertia()
        .component("Products/Index")
        .equals("total", 2);

    Ok(())
}
