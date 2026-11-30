/// 自定义迭代器：斐波那契数列（使用 checked_add 防止溢出）
struct Fibonacci {
    curr: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Self { curr: 0, next: 1 }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let out = self.curr;
        let sum = self.curr.checked_add(self.next)?;
        self.curr = self.next;
        self.next = sum;
        Some(out)
    }
}

fn call_twice<F: Fn()>(f: F) {
    f();
    f();
}

fn call_mut_times<F: FnMut(usize)>(n: usize, mut f: F) {
    for i in 0..n {
        f(i);
    }
}

fn consume_once<F: FnOnce() -> String>(f: F) -> String {
    f()
}

fn main() {
    println!("--- 1. Fn / FnMut / FnOnce 与 move 闭包 ---");
    let prefix = String::from("Rust");
    // 虽然用了 `move` 接管 prefix 所有权，但闭包体内只读取它，因此依然实现 `Fn`！
    let greet = move || println!("  hello from move Fn: {prefix}");
    call_twice(greet);

    let mut total = 0;
    call_mut_times(4, |i| {
        total += i * 10;
    });
    println!("  FnMut 累加结果 total = {total}");

    let owned_payload = String::from("secret-token");
    let taken = consume_once(move || owned_payload); // 移走所有权 -> 仅实现 FnOnce
    println!("  FnOnce 消费返回: {taken}");

    // [反例 1] 取消注释观察 E0525（移走环境的 FnOnce 闭包不能传给要求 Fn 的函数）:
    // let s = String::from("only-once");
    // let only_once = || { drop(s); };
    // call_twice(only_once);

    println!("\n--- 2. 自定义 Iterator + 惰性适配器链 ---");
    let first_ten_even_fibs: Vec<u64> = Fibonacci::new()
        .filter(|n| n % 2 == 0)
        .take(6)
        .collect();
    println!("  前 6 个偶数斐波那契数: {first_ten_even_fibs:?}");

    println!("\n--- 3. 证明惰性求值：只有 collect/sum 等消费者才会驱动执行 ---");
    let nums = [1, 2, 3, 4, 5];
    let lazy_iter = nums.iter().inspect(|x| print!("[visit {x}] ")).map(|x| x * 2);
    println!("  构造完 lazy_iter 后（此时尚未有任何 visit 打印）");
    print!("  调用 take(3).collect(): ");
    let out: Vec<i32> = lazy_iter.take(3).collect();
    println!("\n  结果 = {out:?}（注意 4 和 5 根本没被访问！）");

    println!("\n--- 4. collect::<Result<Vec<_>, _>>() 短路收集 ---");
    let ok_inputs = ["10", "20", "30"];
    let parsed_ok: Result<Vec<i32>, _> = ok_inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("  全部成功: {parsed_ok:?}");

    let bad_inputs = ["10", "oops", "30"];
    let parsed_err: Result<Vec<i32>, _> = bad_inputs.iter().map(|s| s.parse::<i32>()).collect();
    println!("  遇到错误立即短路: {parsed_err:?}");

    // [反例 2] 取消注释观察 E0382（into_iter() 消费 Vec 后不能再使用原 Vec）:
    // let data = vec![1, 2, 3];
    // let _sum: i32 = data.into_iter().sum();
    // println!("{data:?}");
}
