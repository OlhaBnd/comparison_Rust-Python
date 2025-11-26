use std::time::Instant;  
use rand::Rng;
use std::collections::BinaryHeap;

fn main() {
    let start = Instant::now(); // старт часу

    const N: usize = 1000;
    const K: usize = 10;

    let mut rng = rand::thread_rng();
    let mut heap = BinaryHeap::new();

    for _ in 0..N {
        let num: i32 = rng.gen_range(0..=100);

        if heap.len() < K {
            heap.push(num);
        } else if let Some(&min_top) = heap.peek() {
            if num > min_top {
                heap.pop();
                heap.push(num);
            }
        }
    }

    let mut top10: Vec<_> = heap.into_sorted_vec();
    top10.reverse(); // від найбільшого до найменшого

    println!("Top 10 numbers: {:?}", top10);
    println!("Time taken: {:?}", start.elapsed()); // час виконання
}
