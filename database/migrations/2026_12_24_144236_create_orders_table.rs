use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("orders", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("product_id").constrained().restrict_on_delete();
            table.integer("quantity");
            table.decimal("total", 10, 2);
            table.string("status").default("pending");
            table.timestamps();

            table.index(["user_id", "created_at"]);
        })
        .await
}
