use std::collections::HashMap;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::thread;
use std::time::Duration;

use lesson17_exercises::{
    Countdown, MemoryResolver, block_on, map_async, poll_once, resolve_or_fallback, run_all_boxed,
};

struct ThreadedReady {
    state: Arc<Mutex<(bool, Option<Waker>)>>,
    value: i32,
}

impl ThreadedReady {
    fn after(delay: Duration, value: i32) -> Self {
        let state = Arc::new(Mutex::new((false, None::<Waker>)));
        let shared = Arc::clone(&state);
        thread::spawn(move || {
            thread::sleep(delay);
            let mut guard = shared.lock().expect("lock");
            guard.0 = true;
            if let Some(waker) = guard.1.take() {
                waker.wake();
            }
        });
        Self { state, value }
    }
}

impl Future for ThreadedReady {
    type Output = i32;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self.state.lock().expect("lock");
        if guard.0 {
            Poll::Ready(self.value)
        } else {
            guard.1 = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

#[test]
fn test_block_on_with_cross_thread_waker() {
    let ans = block_on(async {
        let a = ThreadedReady::after(Duration::from_millis(20), 21).await;
        let b = ThreadedReady::after(Duration::from_millis(10), 21).await;
        a + b
    });
    assert_eq!(ans, 42);
}

#[test]
fn test_countdown_and_poll_once() {
    let mut cd = pin!(Countdown::new(2));
    // 前两次 poll 应当返回 None（Pending），第三次返回 Some(3)
    assert_eq!(poll_once(cd.as_mut()), None);
    assert_eq!(poll_once(cd.as_mut()), None);
    assert_eq!(poll_once(cd.as_mut()), Some(3));

    // 结合 block_on 验证自唤醒
    assert_eq!(block_on(Countdown::new(0)), 1);
    assert_eq!(block_on(Countdown::new(5)), 6);
}

#[test]
fn test_run_all_boxed_heterogeneous_futures() {
    let futs: Vec<Pin<Box<dyn Future<Output = i32>>>> = vec![
        Box::pin(async { 10 }),
        Box::pin(async {
            let polls = Countdown::new(2).await;
            polls as i32 * 10
        }),
        Box::pin(ThreadedReady::after(Duration::from_millis(10), 7)),
    ];
    let results = block_on(run_all_boxed(futs));
    assert_eq!(results, vec![10, 30, 7]);
}

#[test]
fn test_async_closure_and_afit() {
    let offset = 5;
    let mapped = block_on(map_async(&[1, 2, 3, 4], async |x| {
        Countdown::new(1).await;
        x * 2 + offset
    }));
    assert_eq!(mapped, vec![7, 9, 11, 13]);

    let mut records = HashMap::new();
    records.insert(String::from("api.local"), String::from("10.0.0.1"));
    records.insert(String::from("db.local"), String::from("10.0.0.2"));
    let resolver = MemoryResolver::new(records);

    let resolved = block_on(resolve_or_fallback(
        &resolver,
        &["api.local", "missing.local", "db.local"],
        "127.0.0.1",
    ));
    assert_eq!(
        resolved,
        vec![
            String::from("10.0.0.1"),
            String::from("127.0.0.1"),
            String::from("10.0.0.2"),
        ]
    );
}
