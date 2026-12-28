use futures::stream::{self, StreamExt};
use futures::Stream as FuturesStream;
use std::pin::Pin;
use std::task::{Context, Poll};

use super::prevent_sleep;
use super::Stream;

#[test]
fn test_stream_wrap_with_none_guard() {
    let inner = stream::iter(vec![1, 2, 3]);
    let wrapped = Stream::wrap(inner, None);

    futures::executor::block_on(async move {
        let items: Vec<_> = wrapped.collect().await;
        assert_eq!(items, vec![1, 2, 3]);
    });
}

#[test]
fn test_stream_wrap_with_some_guard() {
    let inner = stream::iter(vec!["a", "b"]);
    let guard = prevent_sleep("test reason");
    let wrapped = Stream::wrap(inner, Some(guard));

    futures::executor::block_on(async move {
        let items: Vec<_> = wrapped.collect().await;
        assert_eq!(items, vec!["a", "b"]);
    });
}

#[test]
fn test_stream_poll_next_passthrough() {
    let inner = stream::iter(vec![10, 20]);
    let mut wrapped = Stream::wrap(inner, None);
    let waker = futures::task::noop_waker();
    let mut cx = Context::from_waker(&waker);

    assert_eq!(
        FuturesStream::poll_next(Pin::new(&mut wrapped), &mut cx),
        Poll::Ready(Some(10))
    );
    assert_eq!(
        FuturesStream::poll_next(Pin::new(&mut wrapped), &mut cx),
        Poll::Ready(Some(20))
    );
    assert_eq!(
        FuturesStream::poll_next(Pin::new(&mut wrapped), &mut cx),
        Poll::Ready(None)
    );
}

#[test]
fn test_prevent_sleep_returns_guard() {
    let _guard = prevent_sleep("test reason");
    // If we get here without panicking, the guard was created successfully.
}

#[test]
fn test_stream_pin_project() {
    use std::pin::pin;

    let inner = stream::iter(vec![42]);
    let wrapped = Stream::wrap(inner, None);
    let mut pinned = pin!(wrapped);
    let waker = futures::task::noop_waker();
    let mut cx = Context::from_waker(&waker);

    assert_eq!(
        FuturesStream::poll_next(Pin::new(&mut pinned), &mut cx),
        Poll::Ready(Some(42))
    );
    assert_eq!(
        FuturesStream::poll_next(Pin::new(&mut pinned), &mut cx),
        Poll::Ready(None)
    );
}
