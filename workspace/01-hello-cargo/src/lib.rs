//! 第 01 课练习：工具链、表达式思维与显式数值语义
//!
//! 请实现以下 4 个函数，完成后运行 `verify_exercise.sh 01` 验证。

/// 任务 1：将百分制分数转换为等级标签（优先使用 `if` 表达式）
/// - `90..=100` -> `"A"`
/// - `80..=89`  -> `"B"`
/// - `70..=79`  -> `"C"`
/// - `60..=69`  -> `"D"`
/// - `0..=59`   -> `"F"`
/// - 其他范围   -> `"Invalid"`
pub fn grade_label(score: i32) -> &'static str {
    // let _ = score;
    // todo!("实现分数等级分类")
    if score > 100 || score < 0 {
        "Invalid"
    } else if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else if score >= 60 {
        "D"
    } else {
        "F"
    }
}

/// 任务 2：安全累加（饱和加法）
/// 使用 `u32::saturating_add` 累加切片中的所有元素，溢出时封顶在 `u32::MAX` 而不 panic。
pub fn saturating_sum(nums: &[u32]) -> u32 {
    // let _ = nums;
    // todo!("实现防溢出的饱和求和")
    let mut sum: u32 = 0;
    for i in 0..nums.len() {
        sum = sum.saturating_add(nums[i]);
    }
    sum
}

/// 任务 3：使用带值 `loop` 计算第 `n` 个斐波那契数（F(0)=0, F(1)=1, F(2)=1, F(3)=2 ...）
/// 要求：使用迭代循环实现（避免指数级递归）。
pub fn fibonacci(n: u32) -> u64 {
    // let _ = n;
    // todo!("使用循环计算第 n 个斐波那契数")
    if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }
    let mut i = 1;
    let mut pre: u64 = 0;
    let mut cur: u64 = 1;
    let result: u64 = loop {
        i += 1;
        let next = pre + cur;
        pre = cur;
        cur = next;
        if i >= n {
            break next;
        }
    };
    result
}

/// 任务 4：查找二维矩阵（切片的切片）中第一个满足 `val > threshold` 的元素坐标 `(row, col)`。
/// 若不存在，返回 `None`。
/// 提示：可以使用带标签的 `'outer: for` 或直接 `return Some((r, c))`。
pub fn find_first_above(matrix: &[&[i32]], threshold: i32) -> Option<(usize, usize)> {
    // let _ = (matrix, threshold);
    // todo!("查找矩阵中第一个大于 threshold 的元素坐标")
    
    let mut i = 0;
    loop {
        if i >= matrix.len() {
            return None;
        }
        for j in 0..matrix[i].len() {
            if matrix[i][j] > threshold {
                return Some((i, j))
            }
        }
        i += 1;
    };
}
