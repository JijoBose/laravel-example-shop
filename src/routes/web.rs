use laravel::prelude::*;

use crate::http::handlers::{about, greetings, welcome, products, orders};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/about", about::show);
    route.get("/greet/{name}", greetings::show);
    route.get("/products", products::index);
    route.get("/products/{product}", products::show);
    route.get("/orders", orders::index);
    route.get("/orders/create", orders::create);
    route.post("/orders", orders::store);

    route.fallback(async || laravel::abort(404));
}
