use std::borrow::Cow;
use std::rc::Rc;

use lesson13_exercises::{IntList, MetricsTracker, TreeNode, normalize_whitespace};

#[test]
fn test_int_list_box() {
    let empty = IntList::new();
    assert!(empty.is_empty());
    assert_eq!(empty.len(), 0);
    assert_eq!(empty.to_vec(), Vec::<i32>::new());

    let list = IntList::new().prepend(30).prepend(20).prepend(10);
    assert!(!list.is_empty());
    assert_eq!(list.len(), 3);
    assert_eq!(list.to_vec(), vec![10, 20, 30]);
}

#[test]
fn test_normalize_whitespace_cow() {
    let clean = normalize_whitespace("hello rust 2024");
    assert!(matches!(clean, Cow::Borrowed("hello rust 2024")));

    let empty = normalize_whitespace("");
    assert!(matches!(empty, Cow::Borrowed("")));

    let spaces = normalize_whitespace("hello   rust    2024");
    assert!(matches!(spaces, Cow::Owned(_)));
    assert_eq!(spaces.as_ref(), "hello rust 2024");

    let tabs = normalize_whitespace("a\tb\t  c \t d");
    assert!(matches!(tabs, Cow::Owned(_)));
    assert_eq!(tabs.as_ref(), "a b c d");
}

#[test]
fn test_metrics_tracker_interior_mutability() {
    // 注意：tracker 是不可变绑定（非 mut），但仍能通过内部可变性安全更新状态
    let tracker = MetricsTracker::new();
    assert_eq!(tracker.hit_count(), 0);
    assert!(tracker.snapshot_events().is_empty());

    tracker.record("login");
    tracker.record("query");
    tracker.record("logout");

    assert_eq!(tracker.hit_count(), 3);
    assert_eq!(
        tracker.snapshot_events(),
        vec![
            String::from("login"),
            String::from("query"),
            String::from("logout"),
        ]
    );

    tracker.clear();
    assert_eq!(tracker.hit_count(), 0);
    assert!(tracker.snapshot_events().is_empty());
}

#[test]
fn test_tree_node_weak_no_cycle_leak() {
    let weak_child;
    let weak_grandchild;

    {
        let root = TreeNode::new("root");
        let child_a = TreeNode::new("child_a");
        let child_b = TreeNode::new("child_b");
        let grandchild = TreeNode::new("grandchild");

        weak_child = Rc::downgrade(&child_a);
        weak_grandchild = Rc::downgrade(&grandchild);

        TreeNode::add_child(&child_a, grandchild);
        TreeNode::add_child(&root, child_a);
        TreeNode::add_child(&root, child_b);

        assert_eq!(root.parent_name(), None);
        assert_eq!(
            root.child_names(),
            vec![String::from("child_a"), String::from("child_b")]
        );

        let upgraded_child = weak_child.upgrade().expect("child_a should be alive");
        assert_eq!(upgraded_child.parent_name().as_deref(), Some("root"));
        assert_eq!(upgraded_child.child_names(), vec![String::from("grandchild")]);

        let upgraded_grand = weak_grandchild
            .upgrade()
            .expect("grandchild should be alive");
        assert_eq!(upgraded_grand.parent_name().as_deref(), Some("child_a"));
    }

    // root 离开作用域后，由于子节点仅弱引用父节点，整棵树必须被完全释放，无循环泄漏
    assert!(
        weak_child.upgrade().is_none(),
        "child_a 应该随 root 一起释放，不应发生循环引用泄漏"
    );
    assert!(
        weak_grandchild.upgrade().is_none(),
        "grandchild 应该随子树一起释放，不应发生循环引用泄漏"
    );
}
