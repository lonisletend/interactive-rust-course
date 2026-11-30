use std::error::Error;
use std::sync::{Arc, Barrier};
use std::thread;

use lesson16_exercises::{
    BatchOp, InMemoryKvStore, KvEngine, KvError, MAX_KEY_LEN, MetricsSnapshot,
};

#[test]
fn test_crud_validation_prefix_and_trait_object() {
    // 验证 KvEngine 满足对象安全，可通过 Arc<dyn KvEngine> 跨线程共享
    let store = InMemoryKvStore::new();
    let engine: Arc<dyn KvEngine> = Arc::new(store.clone());

    assert!(engine.is_empty().expect("is_empty"));
    assert_eq!(engine.len().expect("len"), 0);

    // 基础写入、覆盖与读取
    assert_eq!(
        engine
            .set(String::from("user:2"), String::from("bob"))
            .expect("set"),
        None
    );
    assert_eq!(
        engine
            .set(String::from("user:1"), String::from("alice"))
            .expect("set"),
        None
    );
    assert_eq!(
        engine
            .set(String::from("user:1"), String::from("alice_v2"))
            .expect("overwrite"),
        Some(String::from("alice"))
    );
    assert_eq!(
        engine
            .set(String::from("cfg:mode"), String::from("prod"))
            .expect("set"),
        None
    );

    assert_eq!(
        engine.get("user:1").expect("get"),
        Some(String::from("alice_v2"))
    );
    assert_eq!(engine.get("missing").expect("get missing"), None);
    assert_eq!(engine.len().expect("len"), 3);
    assert!(!engine.is_empty().expect("not empty"));

    // 前缀扫描（必须按字典序确定性返回，空前缀返回所有键）
    assert_eq!(
        engine.keys_with_prefix("user:").expect("prefix"),
        vec![String::from("user:1"), String::from("user:2")]
    );
    assert_eq!(
        engine.keys_with_prefix("").expect("empty prefix"),
        vec![
            String::from("cfg:mode"),
            String::from("user:1"),
            String::from("user:2"),
        ]
    );

    // 删除
    assert_eq!(
        engine.delete("user:2").expect("delete"),
        Some(String::from("bob"))
    );
    assert_eq!(engine.delete("user:2").expect("delete missing"), None);
    assert_eq!(engine.len().expect("len"), 2);

    // 键名校验与 Error Trait 检查
    let empty_err = engine.get("").unwrap_err();
    assert_eq!(empty_err, KvError::EmptyKey);
    assert!(!empty_err.to_string().is_empty());
    let _: &dyn Error = &empty_err;

    let long_key = "k".repeat(MAX_KEY_LEN + 1);
    assert_eq!(
        engine.set(long_key.clone(), String::from("v")),
        Err(KvError::KeyTooLong {
            max: MAX_KEY_LEN,
            actual: MAX_KEY_LEN + 1,
        })
    );
    assert_eq!(
        engine.delete(&long_key),
        Err(KvError::KeyTooLong {
            max: MAX_KEY_LEN,
            actual: MAX_KEY_LEN + 1,
        })
    );

    let m = store.metrics();
    assert_eq!(
        m,
        MetricsSnapshot {
            reads: 2,
            writes: 4,
            deletes: 2,
            cas_succeeded: 0,
            cas_failed: 0,
        }
    );
}

#[test]
fn test_compare_and_swap_semantics() {
    let store = InMemoryKvStore::new();

    // 空键校验
    assert_eq!(
        store.compare_and_swap("", None, Some(String::from("x"))),
        Err(KvError::EmptyKey)
    );

    // 不存在时按期望 Some 更新应失败
    assert!(
        !store
            .compare_and_swap("lock", Some("old"), Some(String::from("new")))
            .expect("cas")
    );
    assert_eq!(store.get("lock").expect("get"), None);

    // Create-if-absent: None -> Some("v1")
    assert!(
        store
            .compare_and_swap("lock", None, Some(String::from("v1")))
            .expect("cas create")
    );
    assert_eq!(store.get("lock").expect("get"), Some(String::from("v1")));

    // Update: Some("v1") -> Some("v2")
    assert!(
        store
            .compare_and_swap("lock", Some("v1"), Some(String::from("v2")))
            .expect("cas update")
    );
    assert_eq!(store.get("lock").expect("get"), Some(String::from("v2")));

    // Delete-if-match: Some("v2") -> None
    assert!(
        store
            .compare_and_swap("lock", Some("v2"), None)
            .expect("cas delete")
    );
    assert_eq!(store.get("lock").expect("get"), None);

    let m = store.metrics();
    assert_eq!(m.cas_succeeded, 3);
    assert_eq!(m.cas_failed, 1);
}

#[test]
fn test_execute_batch_all_or_nothing() {
    let store = InMemoryKvStore::new();
    store
        .set(String::from("k1"), String::from("old1"))
        .expect("seed");

    // 正常原子批处理
    let res = store
        .execute_batch(vec![
            BatchOp::Set {
                key: String::from("k1"),
                value: String::from("new1"),
            },
            BatchOp::Set {
                key: String::from("k2"),
                value: String::from("val2"),
            },
            BatchOp::Delete {
                key: String::from("k1"),
            },
        ])
        .expect("batch ok");

    assert_eq!(
        res,
        vec![
            Some(String::from("old1")),
            None,
            Some(String::from("new1")),
        ]
    );
    assert_eq!(store.get("k1").expect("get k1"), None);
    assert_eq!(store.get("k2").expect("get k2"), Some(String::from("val2")));

    // 包含非法 key 的批次必须整批回滚/拒绝，不产生任何部分写入
    let err = store
        .execute_batch(vec![
            BatchOp::Set {
                key: String::from("should_not_exist"),
                value: String::from("dirty"),
            },
            BatchOp::Delete {
                key: String::from("k2"),
            },
            BatchOp::Set {
                key: String::new(),
                value: String::from("bad"),
            },
        ])
        .unwrap_err();
    assert_eq!(err, KvError::EmptyKey);

    assert_eq!(store.get("should_not_exist").expect("no partial set"), None);
    assert_eq!(
        store.get("k2").expect("no partial delete"),
        Some(String::from("val2"))
    );
}

#[test]
fn test_concurrent_cas_counter_deterministic() {
    let store = InMemoryKvStore::new();
    let num_threads = 8usize;
    let per_thread = 100u64;
    let barrier = Arc::new(Barrier::new(num_threads));

    let mut handles = Vec::with_capacity(num_threads);
    for _ in 0..num_threads {
        let s = store.clone();
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            b.wait();
            for _ in 0..per_thread {
                loop {
                    let current = s.get("counter").expect("read counter");
                    let next_val = current
                        .as_deref()
                        .map_or(1u64, |v| v.parse::<u64>().expect("u64") + 1)
                        .to_string();
                    if s.compare_and_swap("counter", current.as_deref(), Some(next_val))
                        .expect("cas")
                    {
                        break;
                    }
                }
            }
        }));
    }

    for h in handles {
        h.join().expect("worker panicked");
    }

    let expected_total = num_threads as u64 * per_thread;
    assert_eq!(
        store.get("counter").expect("final counter"),
        Some(expected_total.to_string())
    );

    let m = store.metrics();
    assert_eq!(m.cas_succeeded, expected_total);
    assert!(m.reads >= expected_total);
}

#[test]
fn test_concurrent_multi_readers_and_batch_writers() {
    let store = InMemoryKvStore::new();
    // 预置只读热点键
    for i in 0..10 {
        store
            .set(format!("hot:{i}"), format!("v{i}"))
            .expect("seed hot keys");
    }

    let writer_threads = 4usize;
    let reader_threads = 4usize;
    let keys_per_writer = 40usize;
    let barrier = Arc::new(Barrier::new(writer_threads + reader_threads));

    let mut handles = Vec::new();

    for wid in 0..writer_threads {
        let s = store.clone();
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            b.wait();
            for k in 0..keys_per_writer {
                let temp_key = format!("tmp:{wid}:{k}");
                let final_key = format!("w{wid}:{k:03}");
                s.execute_batch(vec![
                    BatchOp::Set {
                        key: temp_key.clone(),
                        value: String::from("staging"),
                    },
                    BatchOp::Set {
                        key: final_key,
                        value: format!("val-{wid}-{k}"),
                    },
                    BatchOp::Delete { key: temp_key },
                ])
                .expect("writer batch");
            }
        }));
    }

    for _ in 0..reader_threads {
        let s = store.clone();
        let b = Arc::clone(&barrier);
        handles.push(thread::spawn(move || {
            b.wait();
            for i in 0..80 {
                let hot_key = format!("hot:{}", i % 10);
                let val = s.get(&hot_key).expect("reader get");
                assert_eq!(val, Some(format!("v{}", i % 10)));

                // 原子批处理保证 tmp:* 键绝不会在写锁外被读者观测到
                let leaked_tmp = s.keys_with_prefix("tmp:").expect("scan tmp");
                assert!(
                    leaked_tmp.is_empty(),
                    "读者不应观察到原子批处理内部的中间态键: {leaked_tmp:?}"
                );
            }
        }));
    }

    for h in handles {
        h.join().expect("thread panicked");
    }

    assert_eq!(
        store.len().expect("final len"),
        10 + writer_threads * keys_per_writer
    );
    for wid in 0..writer_threads {
        let keys = store.keys_with_prefix(&format!("w{wid}:")).expect("prefix");
        assert_eq!(keys.len(), keys_per_writer);
        assert_eq!(
            store.get(&format!("w{wid}:000")).expect("first key"),
            Some(format!("val-{wid}-0"))
        );
    }

    let m = store.metrics();
    assert_eq!(m.reads, (reader_threads * 80 + writer_threads) as u64);
    assert_eq!(
        m.writes,
        (10 + writer_threads * keys_per_writer * 2) as u64
    );
    assert_eq!(m.deletes, (writer_threads * keys_per_writer) as u64);
}
