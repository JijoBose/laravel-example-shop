use laravel::prelude::*;

use crate::http::handlers::{about, greetings, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/about", about::show);
    route.get("/greet/{name}", greetings::show);

    route.fallback(async || laravel::abort(404));
}
