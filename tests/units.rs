use laravel::str::Str;

#[laravel::test]
fn names_become_slugs() {
    assert_eq!("Example Shop!".slug(), "example-shop");
}

#[tokio::test]
async fn slugs_are_lowercase() {
    assert_eq!("Rusty Shop".slug(), "rusty-shop");
}
