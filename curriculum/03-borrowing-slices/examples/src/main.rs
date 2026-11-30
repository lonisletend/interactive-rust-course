fn first_word(s: &str) -> &str {
    let trimmed = s.trim_start();
    match trimmed.find(char::is_whitespace) {
        Some(idx) => &trimmed[..idx],
        None => trimmed,
    }
}

fn sum_slice(nums: &[i32]) -> i32 {
    nums.iter().sum()
}

fn main() {
    println!("--- 1. NLL（非词法生命周期）---");
    let mut scores = vec![10, 20, 30];
    let first = &scores[0];
    println!("first score = {first}"); // first 在此最后一次使用，不可变借用结束
    scores.push(40); // 现在可以安全可变借用
    println!("scores after push = {scores:?}");

    // [反例 1] 取消注释观察 E0502（同时存在可变与不可变借用）:
    // let r = &scores[0];
    // scores.push(50);
    // println!("{r}");

    println!("\n--- 2. 切片参数的通用性（&str / &[T]）---");
    let owned = String::from("  hello rust world  ");
    println!("first_word(String) = {:?}", first_word(&owned));
    println!("first_word(&str)   = {:?}", first_word("cargo-clippy"));

    let arr = [1, 2, 3, 4];
    println!("sum(Vec) = {}, sum(array) = {}", sum_slice(&scores), sum_slice(&arr));

    println!("\n--- 3. split_at_mut 同时可变借用切片两端 ---");
    let mut data = [1, 2, 3, 4, 5, 6];
    let (left, right) = data.split_at_mut(3);
    left[0] *= 10;
    right[0] *= 100;
    println!("data after split_at_mut = {data:?}");

    // [反例 2] 取消注释观察 E0499（不能同时可变借用同一切片两次）:
    // let a = &mut data[0];
    // let b = &mut data[3];
    // *a += *b;
}
