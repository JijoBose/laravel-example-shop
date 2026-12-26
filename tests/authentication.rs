use app::models::{Order, Product, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_are_sent_to_login_when_viewing_orders(app: Application) {
    app.get("/orders").await.assert_redirect_to("/login");
}

#[laravel::test]
async fn users_can_log_in_and_log_out(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let login = app
        .post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await;

    login.assert_redirect_to("/orders").assert_authenticated_as(&user);

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn users_cannot_view_another_users_order(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let other_user = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let order = create!(Order {
        user: &owner,
        product: &product,
        quantity: 2,
        total: product.price.clone() * laravel::numeric::Decimal::from(2),
    })
    .await?;

    app.get(format!("/orders/{}", order.id))
        .acting_as(&other_user)
        .await
        .assert_forbidden();

    app.get(format!("/orders/{}", order.id))
        .acting_as(&owner)
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn web_responses_include_a_timing_header(app: Application) {
    app.get("/products")
        .await
        .assert_ok()
        .assert_header_present("x-response-time-ms");
}
