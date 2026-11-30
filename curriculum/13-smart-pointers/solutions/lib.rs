use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntList {
    Nil,
    Cons(i32, Box<IntList>),
}

impl IntList {
    pub fn new() -> Self {
        IntList::Nil
    }

    pub fn prepend(self, value: i32) -> Self {
        IntList::Cons(value, Box::new(self))
    }

    pub fn len(&self) -> usize {
        let mut count = 0;
        let mut current = self;
        while let IntList::Cons(_, next) = current {
            count += 1;
            current = next;
        }
        count
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn to_vec(&self) -> Vec<i32> {
        let mut out = Vec::new();
        let mut current = self;
        while let IntList::Cons(val, next) = current {
            out.push(*val);
            current = next;
        }
        out
    }
}

impl Default for IntList {
    fn default() -> Self {
        Self::new()
    }
}

pub fn normalize_whitespace(input: &str) -> Cow<'_, str> {
    if !input.contains('\t') && !input.contains("  ") {
        return Cow::Borrowed(input);
    }

    let mut result = String::with_capacity(input.len());
    let mut prev_space = false;
    for ch in input.chars() {
        if ch == ' ' || ch == '\t' {
            if !prev_space {
                result.push(' ');
                prev_space = true;
            }
        } else {
            result.push(ch);
            prev_space = false;
        }
    }
    Cow::Owned(result)
}

#[derive(Debug, Default)]
pub struct MetricsTracker {
    hits: Cell<u64>,
    events: RefCell<Vec<String>>,
}

impl MetricsTracker {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record(&self, event: &str) {
        self.hits.set(self.hits.get() + 1);
        self.events.borrow_mut().push(event.to_string());
    }

    pub fn hit_count(&self) -> u64 {
        self.hits.get()
    }

    pub fn snapshot_events(&self) -> Vec<String> {
        self.events.borrow().clone()
    }

    pub fn clear(&self) {
        self.hits.set(0);
        self.events.borrow_mut().clear();
    }
}

#[derive(Debug)]
pub struct TreeNode {
    pub name: String,
    parent: RefCell<Weak<TreeNode>>,
    children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(name: impl Into<String>) -> Rc<Self> {
        Rc::new(Self {
            name: name.into(),
            parent: RefCell::new(Weak::new()),
            children: RefCell::new(Vec::new()),
        })
    }

    pub fn add_child(parent: &Rc<Self>, child: Rc<Self>) {
        *child.parent.borrow_mut() = Rc::downgrade(parent);
        parent.children.borrow_mut().push(child);
    }

    pub fn parent_name(&self) -> Option<String> {
        self.parent.borrow().upgrade().map(|p| p.name.clone())
    }

    pub fn child_names(&self) -> Vec<String> {
        self.children
            .borrow()
            .iter()
            .map(|c| c.name.clone())
            .collect()
    }
}
