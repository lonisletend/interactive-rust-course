# 第 24 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：什么时候需要关心结构体字段声明顺序，什么时候不需要？

`struct Foo { a: u8, b: u64, c: u8 }` 和 `#[repr(C)] struct Bar { a: u8, b: u64, c: u8 }` 的 `size_of` 分别是多少？为什么不同？

> 参考解析：
> - **`Foo`（默认 `#[repr(Rust)]`）**：**16 字节**。Rust 编译器有权自动重排字段顺序（例如把 `b: u64` 排在最前面，再放 `a`、`c`），从而消除中间 7 字节 padding。
> - **`Bar`（`#[repr(C)]`）**：**24 字节**。`#[repr(C)]` 强制严格按源码声明顺序排布：`a`（偏移 0）+ 7 字节 padding + `b`（偏移 8..16）+ `c`（偏移 16）+ 7 字节尾部 padding = 24 字节。
> 因此：**普通 Rust 结构体通常不必手动排序；但标注 `#[repr(C)]` 的 FFI/二进制协议结构体务必按对齐大小降序排列字段！**

---

## 题 2：`Vec::clear()` 与重新赋值为 `Vec::new()` 在循环复用中有什么性能区别？

```rust
// 写法 A
for batch in batches {
    let mut buf = Vec::new();
    fill(&mut buf, batch);
    send(&buf);
}

// 写法 B
let mut buf = Vec::new();
for batch in batches {
    buf.clear();
    fill(&mut buf, batch);
    send(&buf);
}
```

> 参考解析：
> - **写法 A** 每次迭代都在堆上重新分配并扩容，迭代结束立刻释放（每轮多次 `malloc`/`free`）。
> - **写法 B** 的 `buf.clear()` 只把长度 `len` 置为 `0`（并 drop 元素），**完整保留已分配的堆容量 `capacity`**！经过最初几次迭代达到高水位容量后，后续成千上万轮迭代都是**零堆分配**，大幅降低内存分配器压力与 CPU 缓存抖动。

---

## 题 3：为什么在基准测试中必须同时做到“开启 `--release`”和“使用 `std::hint::black_box`”？

> 参考解析：
> 1. **不开 `--release`**：Debug 构建关闭了大部分 LLVM 优化（内联、循环展开、SIMD 向量化），还保留了整数溢出检查，测出的热点和绝对耗时都与生产环境完全不同（甚至可能差 50 倍以上）。
> 2. **不用 `black_box`**：开启 `--release` 后，LLVM 极其聪明——如果循环输入是编译期常量或计算结果没被观察，编译器会把百万次循环直接折叠成一个常量甚至删成空指令，测出“0 纳秒”的虚假结果。`black_box` 作为编译器不可穿透的黑盒屏障，既阻止常量折叠又阻止死代码消除。

---

## 题 4：为什么 `fn process(s: &String)` 被视为 Rust 经典反模式？应该怎么改？

> 参考解析：
> 接收 `&String` 会产生两个问题：
> 1. **调用面极窄**：字面量 `"hello"`、字符串切片 `&s[0..5]`、`Cow<str>` 都无法直接传入，调用方被迫先 `.to_string()` 多做一次无谓的堆分配；
> 2. **多一次间接解引用**：`&String` 是指向栈上 `String` 头部的指针，再指向堆缓冲区（双重间接寻址），而 `&str` 直接就是 `(ptr, len)` 胖指针。
> 改为 `fn process(s: &str)` 后，凭借 `String: Deref<Target = str>`，`&String`、`&str`、字符串字面量全部无缝兼容且零额外开销！同理，`&Vec<T>` 应改为 `&[T]`。
