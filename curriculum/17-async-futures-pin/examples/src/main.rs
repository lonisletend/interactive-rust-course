use std::future::Future;
use std::marker::PhantomPinned;
use std::pin::{Pin, pin};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use std::thread::{self, Thread};
use std::time::Duration;

/// 1. 仅用标准库实现的极简单线程 block_on 执行器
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

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = Waker::from(Arc::new(ThreadWaker {
        thread: thread::current(),
    }));
    let mut cx = Context::from_waker(&waker);

    // 使用 std::pin::pin! 在栈上安全固定（零堆分配、零 unsafe）
    let mut future = pin!(future);

    loop {
        match future.as_mut().poll(&mut cx) {
            Poll::Ready(output) => return output,
            Poll::Pending => thread::park(),
        }
    }
}

/// 2. 手动实现一个按步数主动让出的 Future
struct CountdownFuture {
    remaining: usize,
}

impl Future for CountdownFuture {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.remaining == 0 {
            println!("  [CountdownFuture] 倒计时归零 -> Poll::Ready");
            Poll::Ready("发射成功")
        } else {
            println!("  [CountdownFuture] 剩余 {} -> 注册唤醒并返回 Pending", self.remaining);
            self.remaining -= 1;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

/// 3. 模拟真实 Reactor：后台线程延迟后触发 Waker
struct DelayState {
    completed: bool,
    waker: Option<Waker>,
}

struct MiniTimer {
    state: Arc<Mutex<DelayState>>,
}

impl MiniTimer {
    fn new(duration: Duration) -> Self {
        let state = Arc::new(Mutex::new(DelayState {
            completed: false,
            waker: None,
        }));
        let shared = Arc::clone(&state);
        thread::spawn(move || {
            thread::sleep(duration);
            let mut guard = shared.lock().expect("lock poisoned");
            guard.completed = true;
            if let Some(waker) = guard.waker.take() {
                waker.wake();
            }
        });
        Self { state }
    }
}

impl Future for MiniTimer {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut guard = self.state.lock().expect("lock poisoned");
        if guard.completed {
            Poll::Ready(())
        } else {
            guard.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

/// 4. Rust 2024 原生 Trait 中的 async fn（AFIT）
trait AsyncGreeting {
    async fn greet(&self, name: &str) -> String;
}

struct FriendlyBot {
    prefix: String,
}

impl AsyncGreeting for FriendlyBot {
    async fn greet(&self, name: &str) -> String {
        MiniTimer::new(Duration::from_millis(10)).await;
        format!("{}, {name}!", self.prefix)
    }
}

/// 5. Rust 2024 async 闭包（AsyncFn）
async fn transform_all<F>(nums: &[i32], f: F) -> Vec<i32>
where
    F: AsyncFn(i32) -> i32,
{
    let mut result = Vec::with_capacity(nums.len());
    for &n in nums {
        result.push(f(n).await);
    }
    result
}

/// 展示 !Unpin 类型（包含 PhantomPinned）
struct Immovable {
    label: String,
    _pin: PhantomPinned,
}

fn main() {
    println!("=== 1. 驱动手写 CountdownFuture ===");
    let msg = block_on(CountdownFuture { remaining: 2 });
    println!("结果: {msg}");

    println!("\n=== 2. 驱动跨线程 Waker 唤醒的 async 块 ===");
    let reply = block_on(async {
        let bot = FriendlyBot {
            prefix: String::from("你好"),
        };
        bot.greet("Rust 2024").await
    });
    println!("收到回复: {reply}");

    println!("\n=== 3. Rust 2024 async 闭包（可借用捕获的环境） ===");
    let factor = 10;
    let doubled = block_on(transform_all(&[1, 2, 3], async |x| {
        CountdownFuture { remaining: 1 }.await;
        x * factor
    }));
    println!("异步闭包映射结果: {doubled:?}");

    println!("\n=== 4. Pin 与 !Unpin 演示 ===");
    let pinned = pin!(Immovable {
        label: String::from("pinned-on-stack"),
        _pin: PhantomPinned,
    });
    println!("固定在栈上的不可移动值: {}", pinned.as_ref().label);

    // [反例 1] 试图把 !Unpin 的值从 Pin<&mut T> 中取出普通 &mut T 会直接编译失败：
    // let mut a = pin!(Immovable { label: "a".into(), _pin: PhantomPinned });
    // let mut b = pin!(Immovable { label: "b".into(), _pin: PhantomPinned });
    // std::mem::swap(a.as_mut().get_mut(), b.as_mut().get_mut());
    // 编译报错：the trait `Unpin` is not implemented for `Immovable`

    // [反例 2] 构造了 Future 却不 .await 或 poll，函数体一行也不会执行（编译器会警告）：
    // let _unused = async { println!("永远不会打印") };
}
