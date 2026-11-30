# 第 02 课概念微测验（供 Skill 交互提问使用，严禁提前展示参考解析）

## 题 1：条件分支中的 Move

下面代码能否编译通过？为什么？

```rust
fn main() {
    let s = String::from("hello");
    let flag = false;
    if flag {
        drop(s);
    }
    println!("{s}");
}
```

> 参考解析：
> **不能编译（E0382）**。Rust 的所有权检查发生在**编译期**，它不会追踪 `flag` 的运行时取值。只要控制流中存在某条路径把 `s` 移动走了（`drop(s)`），后续汇合点就视为 `s` 可能已被移动，禁止再使用。

---

## 题 2：Partial Move 后哪些还能用？

下面代码能否编译通过？

```rust
struct Pair {
    id: i32,
    name: String,
}

fn main() {
    let p = Pair { id: 1, name: String::from("rust") };
    let n = p.name;
    println!("id={}, name={}", p.id, n);
}
```

> 参考解析：
> **可以编译通过！** 输出 `id=1, name=rust`。
> `p.name` 被移走后，`p` 发生了部分移动（Partial Move），因此不能再把 `p` 当作整体使用（例如 `println!("{p:?}")` 会报错），但尚未被移走的字段 `p.id` 依然完全有效。

---

## 题 3：为什么 `String` 不能实现 `Copy`？

如果强行给一个包含 `String` 字段的结构体加上 `#[derive(Copy, Clone)]`，编译器会报错。请从内存安全角度说明本质原因。

> 参考解析：
> `Copy` 意味着赋值时仅做**按位浅拷贝（memcpy）**且不注销原变量。而 `String` 持有堆缓冲区指针并实现了 `Drop`。如果允许浅拷贝，两个 `String` 会同时指向同一块堆内存，离开作用域时触发两次 `Drop` 造成 **Double Free**（内存破坏/安全漏洞）。因此 Rust 规定：`Copy` 与 `Drop` 严格互斥。

---

## 题 4：`for` 循环消费集合的陷阱

下面代码有什么问题？如何最小改动修复？

```rust
fn main() {
    let names = vec![String::from("a"), String::from("b")];
    for name in names {
        println!("{name}");
    }
    println!("total: {}", names.len());
}
```

> 参考解析：
> **编译失败（E0382）**。`for name in names` 会隐式调用 `names.into_iter()`，把整个 `Vec` 的所有权消费掉。循环结束后 `names` 已失效，无法再调用 `names.len()`。
> 最小修复：改为 `for name in &names`（借用迭代，不转移所有权）。
