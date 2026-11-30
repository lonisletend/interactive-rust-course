# 第 11 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：`move` 闭包就一定是 `FnOnce` 吗？

下面代码能否编译通过？闭包 `printer` 实现了 `Fn`、`FnMut`、`FnOnce` 中的哪几个？

```rust
let name = String::from("Rust");
let printer = move || println!("hello {name}");
printer();
printer();
```

> 参考解析：
> **能编译通过**，且 `printer` 同时实现了 **`Fn`、`FnMut` 和 `FnOnce`**！
> `move` 只改变闭包**捕获**环境变量的方式（把 `name` 的所有权移入闭包结构体中），而闭包实现哪个 `Fn*` Trait 取决于**闭包体内如何使用捕获的字段**。这里闭包体只不可变借用了 `self.name` 来打印，没有修改也没有移走它，因此可以无限次调用（实现 `Fn`）。

---

## 题 2：为什么高阶函数优先声明 `FnOnce` 或 `FnMut` 而非 `Fn`？

如果一个函数 `fn apply<F: FnOnce(i32) -> i32>(f: F)` 接受 `FnOnce`，调用方能否传入一个只读取环境的 `Fn` 闭包或普通函数指针 `fn(i32) -> i32`？反过来呢？

> 参考解析：
> **可以**！因为 Trait 继承关系是 `Fn: FnMut`、`FnMut: FnOnce`，所有实现 `Fn` 的闭包和普通函数指针都自动实现 `FnMut` 和 `FnOnce`。
> 反过来，如果函数签名过严地写了 `F: Fn(...)`，调用方就无法传入会修改局部计数器的 `FnMut` 闭包或消费所有权的 `FnOnce` 闭包。因此编写 API 时应遵循“对入参尽可能宽松”原则。

---

## 题 3：惰性求值的经典陷阱

下面代码运行后会输出什么？

```rust
let nums = [1, 2, 3];
let _ = nums.iter().map(|x| {
    println!("processing {x}");
    x * 2
});
println!("done");
```

> 参考解析：
> **只会输出 `done`**，完全不会打印任何 `processing ...`！
> 因为 `.map(...)` 是一个**惰性适配器**，它仅仅返回了一个 `Map` 迭代器结构体，没有消费者（如 `.collect()`、`.count()`、`.for_each()`）驱动调用 `.next()` 时，闭包体一次也不会执行。

---

## 题 4：`collect::<Result<Vec<T>, E>>()` 的短路语义

假设对 `["1", "bad", "3", "4"]` 做 `.iter().map(|s| s.parse::<i32>()).collect::<Result<Vec<i32>, _>>()`，元素 `"3"` 和 `"4"` 会被 `parse` 调用到吗？

> 参考解析：
> **不会被调用到！**
> `Result<V, E>` 的 `FromIterator` 实现在内部迭代拉取元素时，一旦收到第一个 `Err(e)` 就会立即终止循环并返回 `Err(e)`，后续元素 `"3"`、`"4"` 根本不会被拉取解析——兼具优雅的函数式写法与“遇错即停”的高性能。
