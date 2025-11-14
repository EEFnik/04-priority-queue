use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use priority_queue::PriorityQueue;
use std::hint::black_box;

fn bench_push(c: &mut Criterion) {
    let mut group = c.benchmark_group("push");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter(|| {
                let mut pq = PriorityQueue::new();
                for i in 0..size {
                    pq.push(black_box(i));
                }
            });
        });
    }

    group.finish();
}

fn bench_pop(c: &mut Criterion) {
    let mut group = c.benchmark_group("pop");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let mut pq = PriorityQueue::new();
                    for i in 0..size {
                        pq.push(i);
                    }
                    pq
                },
                |mut pq| {
                    while pq.pop().is_some() {}
                },
                criterion::BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

fn bench_from_vec_vs_push(c: &mut Criterion) {
    let mut group = c.benchmark_group("from_vec_vs_push");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::new("from_vec", size), size, |b, &size| {
            let vec: Vec<i32> = (0..size).collect();
            b.iter(|| PriorityQueue::from_vec(black_box(vec.clone())));
        });

        group.bench_with_input(BenchmarkId::new("push_n_times", size), size, |b, &size| {
            b.iter(|| {
                let mut pq = PriorityQueue::new();
                for i in 0..size {
                    pq.push(black_box(i));
                }
            });
        });
    }

    group.finish();
}

fn bench_peek(c: &mut Criterion) {
    let mut group = c.benchmark_group("peek");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            let mut pq = PriorityQueue::new();
            for i in 0..size {
                pq.push(i);
            }

            b.iter(|| {
                black_box(pq.peek());
            });
        });
    }

    group.finish();
}

fn bench_merge(c: &mut Criterion) {
    let mut group = c.benchmark_group("merge");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let mut pq1 = PriorityQueue::new();
                    let mut pq2 = PriorityQueue::new();
                    for i in 0..size / 2 {
                        pq1.push(i);
                        pq2.push(i + size / 2);
                    }
                    (pq1, pq2)
                },
                |(mut pq1, pq2)| {
                    pq1.merge(pq2);
                    black_box(pq1);
                },
                criterion::BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

fn bench_worst_case(c: &mut Criterion) {
    let mut group = c.benchmark_group("worst_case");

    // Push sorted (worst case for some heaps)
    group.bench_function("push_sorted_ascending", |b| {
        b.iter(|| {
            let mut pq = PriorityQueue::new();
            for i in 0..1000 {
                pq.push(black_box(i));
            }
        });
    });

    group.bench_function("push_sorted_descending", |b| {
        b.iter(|| {
            let mut pq = PriorityQueue::new();
            for i in (0..1000).rev() {
                pq.push(black_box(i));
            }
        });
    });

    group.bench_function("push_random", |b| {
        b.iter(|| {
            let mut pq = PriorityQueue::new();
            for i in 0..1000 {
                pq.push(black_box(i * 7 % 1000));
            }
        });
    });

    group.finish();
}

fn bench_iterator(c: &mut Criterion) {
    let mut group = c.benchmark_group("iterator");

    for size in [100, 1_000, 10_000].iter() {
        group.bench_with_input(BenchmarkId::from_parameter(size), size, |b, &size| {
            b.iter_batched(
                || {
                    let mut pq = PriorityQueue::new();
                    for i in 0..size {
                        pq.push(i);
                    }
                    pq
                },
                |pq| {
                    let sum: i32 = pq.into_iter().sum();
                    black_box(sum);
                },
                criterion::BatchSize::SmallInput,
            );
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_push,
    bench_pop,
    bench_from_vec_vs_push,
    bench_peek,
    bench_merge,
    bench_worst_case,
    bench_iterator
);

criterion_main!(benches);
