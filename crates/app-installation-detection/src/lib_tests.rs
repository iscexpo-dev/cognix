use super::make_router;

#[test]
fn test_make_router_returns_router() {
    let router = make_router();
    // Just verifying the router is constructed without panicking.
    let _ = router;
}
