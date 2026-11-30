use std::thread;

pub fn parallel_sum(data: &[i64], num_threads: usize) -> i64 {
    if data.is_empty() {
        return 0;
    }

    let threads = num_threads.clamp(1, data.len());
    let chunk_size = data.len().div_ceil(threads);

    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();

        handles
            .into_iter()
            .map(|h| h.join().expect("worker thread panicked"))
            .sum()
    })
}

pub fn parallel_map_in_place<T, F>(data: &mut [T], num_threads: usize, f: F)
where
    T: Send,
    F: Fn(&mut T) + Sync,
{
    if data.is_empty() {
        return;
    }

    let threads = num_threads.clamp(1, data.len());
    let chunk_size = data.len().div_ceil(threads);
    let f_ref = &f;

    thread::scope(|s| {
        for chunk in data.chunks_mut(chunk_size) {
            s.spawn(move || {
                for item in chunk {
                    f_ref(item);
                }
            });
        }
    });
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskReport {
    pub succeeded: Vec<i32>,
    pub panicked: usize,
}

pub fn run_isolated_tasks<F>(tasks: Vec<F>) -> TaskReport
where
    F: FnOnce() -> i32 + Send + 'static,
{
    let handles: Vec<_> = tasks.into_iter().map(thread::spawn).collect();

    let mut succeeded = Vec::new();
    let mut panicked = 0;

    for handle in handles {
        match handle.join() {
            Ok(val) => succeeded.push(val),
            Err(_) => panicked += 1,
        }
    }

    TaskReport {
        succeeded,
        panicked,
    }
}

pub fn parallel_count_matching(lines: &[&str], needle: &str, num_threads: usize) -> usize {
    if lines.is_empty() {
        return 0;
    }

    let threads = num_threads.clamp(1, lines.len());
    let chunk_size = lines.len().div_ceil(threads);

    thread::scope(|s| {
        let handles: Vec<_> = lines
            .chunks(chunk_size)
            .map(|chunk| {
                s.spawn(move || chunk.iter().filter(|line| line.contains(needle)).count())
            })
            .collect();

        handles
            .into_iter()
            .map(|h| h.join().expect("worker thread panicked"))
            .sum()
    })
}
