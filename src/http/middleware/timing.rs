use laravel::http::{Next, middleware};
use laravel::prelude::*;
use std::time::Instant;

#[middleware]
pub async fn log_request_time(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let method = request.method().clone();
    let path = request.uri().path().to_string();

    let mut response = next.run(request).await;

    let elapsed = started.elapsed();
    tracing::info!(%method, %path, elapsed_ms = elapsed.as_secs_f64() * 1000.0, "Request handled");

    if let Ok(value) = elapsed.as_millis().to_string().parse() {
        response.headers_mut().insert("x-response-time-ms", value);
    }

    response
}
