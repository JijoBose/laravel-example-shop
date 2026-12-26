use app::models::{Product, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get("/orders").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn a_user_can_place_an_order(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "2".to_string())])
        .await
        .assert_redirect();

    app.assert_database_has(
        "orders",
        json!({ "user_id": user.id, "product_id": product.id, "quantity": 2 }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn an_order_needs_a_valid_quantity(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "0".to_string())])
        .await
        .assert_invalid(&["quantity"]);

    app.assert_database_count("orders", 0).await;

    Ok(())
}
