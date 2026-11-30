use std::collections::HashMap;
use std::future::Future;
use std::pin::{Pin, pin};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};

struct ThreadWaker {
    thread: Thread,
}

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.thread.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.thread.unpark();
    }
}

pub fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWaker {
        thread: thread::current(),
    }));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

pub struct Countdown {
    remaining: usize,
    polls: usize,
}

impl Countdown {
    pub fn new(steps: usize) -> Self {
        Self {
            remaining: steps,
            polls: 0,
        }
    }
}

impl Future for Countdown {
    type Output = usize;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        self.polls += 1;
        if self.remaining == 0 {
            Poll::Ready(self.polls)
        } else {
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

pub fn poll_once<F: Future>(fut: Pin<&mut F>) -> Option<F::Output> {
    let mut cx = Context::from_waker(Waker::noop());
    match fut.poll(&mut cx) {
        Poll::Ready(val) => Some(val),
        Poll::Pending => None,
    }
}

pub async fn run_all_boxed(futures: Vec<Pin<Box<dyn Future<Output = i32>>>>) -> Vec<i32> {
    let mut results = Vec::with_capacity(futures.len());
    for fut in futures {
        results.push(fut.await);
    }
    results
}

pub async fn map_async<F>(items: &[i32], f: F) -> Vec<i32>
where
    F: AsyncFn(i32) -> i32,
{
    let mut out = Vec::with_capacity(items.len());
    for &item in items {
        out.push(f(item).await);
    }
    out
}

#[allow(async_fn_in_trait)]
pub trait AsyncResolver {
    async fn resolve(&self, host: &str) -> Option<String>;
}

pub struct MemoryResolver {
    records: HashMap<String, String>,
}

impl MemoryResolver {
    pub fn new(records: HashMap<String, String>) -> Self {
        Self { records }
    }
}

impl AsyncResolver for MemoryResolver {
    async fn resolve(&self, host: &str) -> Option<String> {
        Countdown::new(1).await;
        self.records.get(host).cloned()
    }
}

pub async fn resolve_or_fallback<R: AsyncResolver>(
    resolver: &R,
    hosts: &[&str],
    fallback: &str,
) -> Vec<String> {
    let mut out = Vec::with_capacity(hosts.len());
    for &host in hosts {
        let resolved = resolver
            .resolve(host)
            .await
            .unwrap_or_else(|| fallback.to_string());
        out.push(resolved);
    }
    out
}
