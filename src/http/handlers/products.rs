use laravel::cache;
use laravel::inertia::{self, Page, props};
use laravel::pagination::Paginator;
use laravel::prelude::*;
use serde::Serialize;

use crate::models::Product;

#[laravel::query]
#[derive(Serialize)]
pub struct ProductFilters {
    pub search: Option<String>,
}

pub async fn index(Query(filters): Query<ProductFilters>) -> laravel::Result<Page> {
    let mut query = Product::query();

    if let Some(search) = filters.search.as_deref().filter(|s| !s.is_empty()) {
        query = query.filter(Product::name.contains(search));
    }

    let products: Paginator<Product> = query.order_by(Product::name).order_by(Product::id).paginate(12).await?;
    let total: u64 = cache::remember("products:count", 5.minutes(), async || Product::query().count().await).await?;

    Ok(inertia::render("Products/Index", props! { products, filters, total }))
}

pub async fn show(product: Product) -> laravel::Result<Page> {
    let order_count = product.orders().count().await?;

    Ok(inertia::render(
        "Products/Show",
        props! { product, orderCount => order_count },
    ))
}
