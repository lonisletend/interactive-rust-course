use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// 1. Box<T> 用于递归数据结构
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

impl List {
    fn sum(&self) -> i32 {
        match self {
            List::Cons(val, next) => val + next.sum(),
            List::Nil => 0,
        }
    }
}

fn greet(name: &str) {
    println!("  Hello, {name}!");
}

/// 4. 使用 Weak<T> 破除父子循环引用
struct Node {
    label: String,
    parent: RefCell<Weak<Node>>,
    children: RefCell<Vec<Rc<Node>>>,
}

impl Drop for Node {
    fn drop(&mut self) {
        println!("  [Drop] 释放树节点: {}", self.label);
    }
}

/// 5. Cow<'a, str>: 仅在需要替换时分配堆内存
fn escape_newlines(input: &str) -> Cow<'_, str> {
    if input.contains('\n') {
        Cow::Owned(input.replace('\n', "\\n"))
    } else {
        Cow::Borrowed(input)
    }
}

fn main() {
    println!("--- 1. Box<T> 与 Deref 强制转换 ---");
    let list = List::Cons(10, Box::new(List::Cons(20, Box::new(List::Nil))));
    println!("  list sum = {}", list.sum());

    let boxed_name = Box::new(String::from("Rust 2024"));
    // Deref Coercion: &Box<String> -> &String -> &str
    greet(&boxed_name);

    println!("\n--- 2. Rc<T> 单线程共享所有权 ---");
    let shared_cfg = Rc::new(String::from("mode=production"));
    println!("  初始 strong_count = {}", Rc::strong_count(&shared_cfg));
    {
        let reader_a = Rc::clone(&shared_cfg);
        let reader_b = Rc::clone(&shared_cfg);
        println!(
            "  克隆两份后 strong_count = {}, 值 = {reader_a} / {reader_b}",
            Rc::strong_count(&shared_cfg)
        );
    }
    println!("  作用域结束后 strong_count = {}", Rc::strong_count(&shared_cfg));

    // [反例 1] Rc<T> 默认只读，无法直接获取可变引用 (E0596):
    // shared_cfg.push_str(",debug=1");

    // [反例 2] Rc<T> 不是 Send，不能发送到其他线程 (E0277):
    // let rc_for_thread = Rc::clone(&shared_cfg);
    // std::thread::spawn(move || println!("{rc_for_thread}"));

    println!("\n--- 3. Cell<T> 与 RefCell<T> 内部可变性 ---");
    let counter = Cell::new(0u32);
    counter.set(counter.get() + 1);
    counter.set(counter.get() + 5);
    println!("  Cell counter = {}", counter.get());

    // [反例 3] Cell::get 要求 T: Copy，非 Copy 类型无法直接 get (E0277):
    // let cell_str = Cell::new(String::from("hi"));
    // let _ = cell_str.get();

    let shared_log: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let logger_a = Rc::clone(&shared_log);
    let logger_b = Rc::clone(&shared_log);
    logger_a.borrow_mut().push(String::from("boot"));
    logger_b.borrow_mut().push(String::from("ready"));
    println!("  Rc<RefCell<Vec>> logs = {:?}", shared_log.borrow());

    // [反例 4] RefCell 运行期违反借用规则会在运行期 panic (BorrowMutError):
    // let _r1 = shared_log.borrow();
    // let _r2 = shared_log.borrow_mut(); // 运行期 panic!

    println!("\n--- 4. Weak<T> 破除循环引用 ---");
    {
        let root = Rc::new(Node {
            label: String::from("root"),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        });
        let leaf = Rc::new(Node {
            label: String::from("leaf"),
            parent: RefCell::new(Rc::downgrade(&root)),
            children: RefCell::new(Vec::new()),
        });
        root.children.borrow_mut().push(Rc::clone(&leaf));

        println!(
            "  root strong={}, weak={}",
            Rc::strong_count(&root),
            Rc::weak_count(&root)
        );
        let parent_label = leaf
            .parent
            .borrow()
            .upgrade()
            .map(|p| p.label.clone());
        println!("  leaf.parent = {parent_label:?}");
        println!("  即将离开作用域，观察 root 和 leaf 是否正常 Drop:");
    }

    println!("\n--- 5. Cow<'a, str> 写时复制 ---");
    for sample in ["clean single line", "line1\nline2"] {
        let escaped = escape_newlines(sample);
        let kind = match escaped {
            Cow::Borrowed(_) => "Borrowed (零分配)",
            Cow::Owned(_) => "Owned (已分配)",
        };
        println!("  {sample:?} -> {escaped:?} [{kind}]");
    }
}
