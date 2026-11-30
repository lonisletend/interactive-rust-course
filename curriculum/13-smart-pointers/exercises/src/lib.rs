//! 第 13 课练习：智能指针（Box / Rc / Weak / Cow）与内部可变性（Cell / RefCell）
//!
//! 请实现以下 4 个任务，完成后运行 `verify_exercise.sh 13` 验证。

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

/// 任务 1：使用 `Box<T>` 实现不可变单向整数链表
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntList {
    Nil,
    Cons(i32, Box<IntList>),
}

impl IntList {
    /// 创建一个空链表 `IntList::Nil`
    pub fn new() -> Self {
        todo!("返回空链表 IntList::Nil")
    }

    /// 在链表头部插入元素，返回新链表
    pub fn prepend(self, value: i32) -> Self {
        let _ = (self, value);
        todo!("使用 Box::new 构造新的 Cons 节点")
    }

    /// 返回链表节点数量
    pub fn len(&self) -> usize {
        let _ = self;
        todo!("计算链表长度")
    }

    /// 判断链表是否为空
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// 将链表中的元素按从头到尾的顺序收集为 `Vec<i32>`
    pub fn to_vec(&self) -> Vec<i32> {
        let _ = self;
        todo!("遍历链表收集元素到 Vec")
    }
}

impl Default for IntList {
    fn default() -> Self {
        Self::new()
    }
}

/// 任务 2：使用 `Cow<'a, str>` 实现零拷贝空白规范化
///
/// 规则：
/// - 如果 `input` 中**不包含**制表符 `'\t'` 且**不包含**连续两个空格 `"  "`，
///   必须直接返回 `Cow::Borrowed(input)`（零堆分配！）。
/// - 否则，将任意连续的 `' '` 或 `'\t'` 序列折叠为单个 `' '`，返回 `Cow::Owned(...)`。
///
/// 示例：
/// - `"hello rust"` -> `Cow::Borrowed("hello rust")`
/// - `""` -> `Cow::Borrowed("")`
/// - `"hello  rust"` -> `Cow::Owned("hello rust".to_string())`
/// - `"a\tb\t  c"` -> `Cow::Owned("a b c".to_string())`
pub fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    let _ = input;
    todo!("无多余空白时零拷贝返回 Borrowed，否则折叠空白并返回 Owned")
}

/// 任务 3：使用 `Cell<T>` 和 `RefCell<T>` 实现通过 `&self` 记录指标的追踪器
///
/// 要求：所有变更方法均仅接收不可变借用 `&self`（展示内部可变性）。
#[derive(Debug, Default)]
pub struct MetricsTracker {
    hits: Cell<u64>,
    events: RefCell<Vec<String>>,
}

impl MetricsTracker {
    /// 创建一个空的 `MetricsTracker`
    pub fn new() -> Self {
        Self::default()
    }

    /// 记录一条事件：将 `hits` 加 1，并将 `event` 追加到内部事件列表
    pub fn record(&self, event: &str) {
        let _ = (self, event);
        let _ = (&self.hits, &self.events);
        todo!("使用 Cell 与 RefCell 更新计数和事件列表")
    }

    /// 读取当前命中次数
    pub fn hit_count(&self) -> u64 {
        let _ = self;
        todo!("从 Cell 读取命中次数")
    }

    /// 返回当前已记录事件的快照副本
    pub fn snapshot_events(&self) -> Vec<String> {
        let _ = self;
        todo!("借用 RefCell 克隆事件列表")
    }

    /// 清空命中次数（归零）与所有已记录事件
    pub fn clear(&self) {
        let _ = self;
        todo!("重置 Cell 与清空 RefCell 中的 Vec")
    }
}

/// 任务 4：使用 `Rc<RefCell<T>>` 与 `Weak<T>` 实现无循环引用泄漏的双向树节点
#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    /// 创建一个新的树节点，返回 `Rc<TreeNode>`
    pub fn new(name: impl Into<String>) -> Rc<Self> {
        let _ = name;
        todo!("构造没有父节点和子节点的 Rc<TreeNode>")
    }

    /// 将 `child` 挂载为 `parent` 的子节点：
    /// - 将 `child.parent` 设为指向 `parent` 的弱引用（`Rc::downgrade`）
    /// - 将 `child` 追加到 `parent.children` 中
    pub fn add_child(parent: &Rc<Self>, child: Rc<Self>) {
        let _ = (parent, child);
        let _ = (&parent.parent, &parent.children);
        todo!("建立父强引用子、子弱引用父的关系")
    }

    /// 获取父节点名称：若无父节点或父节点已被释放，返回 `None`
    pub fn parent_name(&self) -> Option<String> {
        let _ = self;
        todo!("尝试 upgrade 弱引用并返回父节点 name 的克隆")
    }

    /// 返回所有直接子节点的名称列表（按添加顺序）
    pub fn child_names(&self) -> Vec<String> {
        let _ = self;
        todo!("借用 children 并收集每个子节点的 name")
    }
}
