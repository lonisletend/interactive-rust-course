use std::cell::RefCell;
use std::sync::{Arc, Mutex};
use std::thread;

fn assert_send<T: Send>() {}
fn assert_sync<T: Sync>() {}

fn main() {
    println!("--- 1. thread::spawn + move + JoinHandle ---");
    let message = String::from("hello from worker thread");
    let handle = thread::spawn(move || {
        println!("  [worker] 收到所有权数据: {message}");
        message.len()
    });
    let len = handle.join().expect("worker should not panic");
    println!("  [main] worker 返回长度: {len}");

    // [反例 1] 缺少 move 时尝试借用局部栈变量 (E0373):
    // let local = String::from("stack data");
    // thread::spawn(|| println!("{local}"));

    // [反例 2] Rc<T> 不是 Send，跨线程发送直接编译失败 (E0277):
    // let rc = std::rc::Rc::new(42);
    // thread::spawn(move || println!("{rc}"));

    println!("\n--- 2. 子线程 Panic 隔离 ---");
    let risky = thread::spawn(|| -> i32 {
        panic!("simulated worker failure");
    });
    match risky.join() {
        Ok(val) => println!("  成功返回: {val}"),
        Err(_) => println!("  捕获到子线程 panic，主线程依然健壮运行！"),
    }

    println!("\n--- 3. thread::scope 零拷贝借用栈数据 ---");
    let numbers = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let total: i32 = thread::scope(|s| {
        let mid = numbers.len() / 2;
        let (left, right) = numbers.split_at(mid);
        let h1 = s.spawn(|| left.iter().sum::<i32>());
        let h2 = s.spawn(|| right.iter().sum::<i32>());
        h1.join().expect("left") + h2.join().expect("right")
    });
    // scope 返回后，numbers 仍在主线程有效且从未被克隆
    println!("  numbers = {numbers:?}, scoped parallel sum = {total}");

    println!("\n--- 4. thread::scope + chunks_mut 无锁并行原地修改 ---");
    let mut scores = vec![10, 20, 30, 40, 50, 60];
    thread::scope(|s| {
        for chunk in scores.chunks_mut(2) {
            s.spawn(move || {
                for score in chunk {
                    *score *= 2;
                }
            });
        }
    });
    println!("  翻倍后的 scores = {scores:?}");

    println!("\n--- 5. 编译期 Send / Sync 静态验证 ---");
    assert_send::<String>();
    assert_sync::<String>();
    assert_send::<Arc<String>>();
    assert_sync::<Arc<String>>();
    assert_send::<RefCell<i32>>(); // RefCell 可以独占移交到另一线程
    assert_sync::<Mutex<RefCell<i32>>>(); // Mutex 只需 T: Send 即可成为 Sync！

    // [反例 3] RefCell<T> 不是 Sync，不能多线程共享 &RefCell<T> (E0277):
    // assert_sync::<RefCell<i32>>();

    // [反例 4] Rc<T> 既非 Send 也非 Sync (E0277):
    // assert_send::<std::rc::Rc<i32>>();
    println!("  所有 Send / Sync 编译期静态断言均通过！");
}
