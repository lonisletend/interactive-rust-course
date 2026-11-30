struct Guard {
    name: &'static str,
}

impl Drop for Guard {
    fn drop(&mut self) {
        println!("  [Drop] 释放资源: {}", self.name);
    }
}

struct UserRecord {
    id: u64,
    username: String,
}

fn take_and_return(mut s: String) -> String {
    s.push_str(" (owned & transformed)");
    s
}

fn main() {
    println!("--- 1. Copy vs Move vs Clone ---");
    let a = 42;
    let b = a; // i32 是 Copy，a 和 b 各自有效
    println!("Copy: a={a}, b={b}");

    let s1 = String::from("hello");
    let s2 = s1; // String 发生 Move，s1 此后不可用
    let s3 = s2.clone(); // 显式深拷贝
    println!("Move & Clone: s2={s2}, s3={s3}");

    // [反例] 取消注释观察 E0382 (borrow of moved value):
    // println!("{s1}");

    println!("\n--- 2. 函数所有权往返 ---");
    let msg = String::from("payload");
    let msg = take_and_return(msg); // 通过 shadowing 接回所有权
    println!("returned: {msg}");

    println!("\n--- 3. 部分移动 (Partial Move) ---");
    let user = UserRecord {
        id: 7,
        username: String::from("alice"),
    };
    let moved_name = user.username; // 仅移走 username 字段
    // user 整体已不能使用，但 Copy 字段 user.id 依然可访问
    println!("moved_name={moved_name}, remaining user.id={}", user.id);

    println!("\n--- 4. std::mem::take 所有权置换 ---");
    let mut buffer = String::from("buffered data");
    let extracted = std::mem::take(&mut buffer);
    println!("extracted={extracted:?}, buffer_after_take={buffer:?}");

    println!("\n--- 5. 确定性 Drop 顺序 (LIFO) 与提前 drop ---");
    {
        let _first = Guard { name: "first" };
        let second = Guard { name: "second" };
        let _third = Guard { name: "third" };
        println!("  即将提前释放 second");
        drop(second); // 移交所有权给 std::mem::drop，立刻析构
        println!("  准备离开作用域（剩余资源按 LIFO 释放）");
    }
}
