use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{about, auth, greetings, orders, products, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/about", about::show);
    route.get("/greet/{name}", greetings::show);
    route.get("/products", products::index);
    route.get("/products/{product}", products::show);
    route.middleware(Authenticate).group(|route| {
        route.get("/orders", orders::index);
        route.get("/orders/create", orders::create);
        route.post("/orders", orders::store);
        route.get("/orders/{order}", orders::show);
    });

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route.post("/logout", auth::logout);

    route.fallback(async || laravel::abort(404));
}
