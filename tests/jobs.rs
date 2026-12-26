use app::jobs::SendOrderConfirmation;
use app::mail::OrderPlaced;
use app::models::{Product, User};
use laravel::mail;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn placing_an_order_queues_a_confirmation(app: Application) -> laravel::Result<()> {
    let queue = queue::fake();
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await
        .assert_redirect();

    queue.assert_pushed_times::<SendOrderConfirmation>(1);

    Ok(())
}

#[laravel::test]
async fn the_confirmation_job_emails_the_customer(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;
    let product = Product::factory().create().await?;

    app.post("/orders")
        .acting_as(&user)
        .form([("product_id", product.id.to_string()), ("quantity", "1".to_string())])
        .await
        .assert_redirect();

    mail.assert_sent_to::<OrderPlaced>(&user.email);

    Ok(())
}
