use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};
use step08_concurrency::*;

const EXAMPLE: &str = "6\n7\n27\n1\n97\n";

/// Waits until `count` threads have arrived. Gives up after two seconds.
fn meet(arrived: &AtomicUsize, count: usize) -> bool {
    arrived.fetch_add(1, Ordering::SeqCst);
    let start = Instant::now();
    while arrived.load(Ordering::SeqCst) < count {
        if start.elapsed() > Duration::from_secs(2) {
            return false;
        }
        thread::yield_now();
    }
    true
}

#[test]
fn counts_steps() {
    assert_eq!(collatz_steps(1), 0);
    assert_eq!(collatz_steps(6), 8);
    assert_eq!(collatz_steps(27), 111);
}

#[test]
fn reduces_in_order() {
    let words = ["a", "b", "c", "d", "e", "f", "g"];
    for workers in 1..=10 {
        let text = par_map_reduce(&words, workers, |w| w.to_string(), |a, b| a + &b);
        assert_eq!(text.as_deref(), Some("abcdefg"), "{workers} workers");
    }
}

#[test]
fn empty_input_gives_none() {
    let empty: [u32; 0] = [];
    assert_eq!(par_map_reduce(&empty, 4, |x| *x, |a, b| a + b), None);
}

#[test]
fn map_runs_in_parallel() {
    let arrived = AtomicUsize::new(0);
    let all_met = par_map_reduce(&[0; 4], 4, |_| meet(&arrived, 4), |a, b| a && b);
    assert_eq!(all_met, Some(true));
}

#[test]
fn pool_runs_jobs_in_parallel() {
    let arrived = Arc::new(AtomicUsize::new(0));
    let met = Arc::new(AtomicUsize::new(0));
    let pool = Pool::new(4);
    for _ in 0..4 {
        let (arrived, met) = (Arc::clone(&arrived), Arc::clone(&met));
        pool.execute(move || {
            if meet(&arrived, 4) {
                met.fetch_add(1, Ordering::SeqCst);
            }
        });
    }
    drop(pool);
    assert_eq!(met.load(Ordering::SeqCst), 4);
}

#[test]
fn drop_finishes_all_jobs() {
    let done = Arc::new(AtomicUsize::new(0));
    let pool = Pool::new(2);
    for _ in 0..50 {
        let done = Arc::clone(&done);
        pool.execute(move || {
            thread::sleep(Duration::from_millis(1));
            done.fetch_add(1, Ordering::SeqCst);
        });
    }
    drop(pool);
    assert_eq!(done.load(Ordering::SeqCst), 50);
}

#[test]
fn example_part1() {
    assert_eq!(part1(EXAMPLE), 253);
}

#[test]
fn example_part2() {
    assert_eq!(part2(EXAMPLE), 97);
}
