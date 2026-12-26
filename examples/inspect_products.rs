use app::models::Product;
use laravel::db;

#[tokio::main]
async fn main() -> laravel::Result<()> {
    let app = app::create();

    app.scope(async || {
        let products = Product::query().latest(Product::created_at).limit(5).get().await?;
        dbg!(&products);

        let sql = Product::query().filter(Product::stock.gt(0)).to_sql()?;
        println!("{}", sql.text());

        let count = db::table("products").count().await?;
        println!("products: {count}");

        laravel::Result::Ok(())
    })
    .await
}
