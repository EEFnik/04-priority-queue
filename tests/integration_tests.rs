use priority_queue::PriorityQueue;
use std::cmp::Ordering;

#[test]
fn test_full_workflow() {
    let mut pq = PriorityQueue::new();
    for num in [10, 5, 15, 3, 7, 12, 20, 1, 4] {
        pq.push(num);
    }

    assert_eq!(pq.len(), 9);
    assert!(!pq.is_empty());
    assert_eq!(pq.peek(), Some(&1));
    assert_eq!(pq.len(), 9);
    assert_eq!(pq.pop(), Some(1));
    assert_eq!(pq.pop(), Some(3));
    assert_eq!(pq.pop(), Some(4));
    assert_eq!(pq.pop(), Some(5));
    assert_eq!(pq.pop(), Some(7));
    assert_eq!(pq.pop(), Some(10));
    assert_eq!(pq.pop(), Some(12));
    assert_eq!(pq.pop(), Some(15));
    assert_eq!(pq.pop(), Some(20));
    assert_eq!(pq.pop(), None);
    assert!(pq.is_empty());
}

#[test]
fn test_alternating_push_pop() {
    let mut pq = PriorityQueue::new();
    pq.push(5);
    pq.push(3);
    assert_eq!(pq.pop(), Some(3));

    pq.push(7);
    pq.push(1);
    assert_eq!(pq.pop(), Some(1));

    pq.push(9);
    assert_eq!(pq.pop(), Some(5));
    assert_eq!(pq.pop(), Some(7));
    assert_eq!(pq.pop(), Some(9));
    assert_eq!(pq.pop(), None);
}

#[test]
fn test_with_chars() {
    let mut pq = PriorityQueue::new();

    for ch in ['z', 'a', 'm', 'b', 'y', 'c'] {
        pq.push(ch);
    }

    let mut result = String::new();
    while let Some(ch) = pq.pop() {
        result.push(ch);
    }

    assert_eq!(result, "abcmyz");
}

#[test]
fn test_with_tuples() {
    let mut pq = PriorityQueue::new();

    pq.push((3, "Low"));
    pq.push((1, "High"));
    pq.push((2, "Medium"));
    pq.push((1, "Also High"));

    assert_eq!(pq.pop(), Some((1, "Also High")));
    assert_eq!(pq.pop(), Some((1, "High")));
    assert_eq!(pq.pop(), Some((2, "Medium")));
    assert_eq!(pq.pop(), Some((3, "Low")));
}

#[derive(Debug, Eq, PartialEq)]
struct Event {
    time: u64,
    name: String,
}

impl Ord for Event {
    fn cmp(&self, other: &Self) -> Ordering {
        self.time.cmp(&other.time)
    }
}

impl PartialOrd for Event {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[test]
fn test_with_custom_struct() {
    let mut pq = PriorityQueue::new();

    pq.push(Event {
        time: 100,
        name: "Event C".into(),
    });
    pq.push(Event {
        time: 50,
        name: "Event A".into(),
    });
    pq.push(Event {
        time: 75,
        name: "Event B".into(),
    });

    let first = pq.pop().unwrap();
    assert_eq!(first.time, 50);
    assert_eq!(first.name, "Event A");

    let second = pq.pop().unwrap();
    assert_eq!(second.time, 75);
    assert_eq!(second.name, "Event B");

    let third = pq.pop().unwrap();
    assert_eq!(third.time, 100);
    assert_eq!(third.name, "Event C");
}

#[test]
fn test_single_element_operations() {
    let mut pq = PriorityQueue::new();

    pq.push(42);
    assert_eq!(pq.len(), 1);
    assert_eq!(pq.peek(), Some(&42));
    assert_eq!(pq.pop(), Some(42));
    assert!(pq.is_empty());
    assert_eq!(pq.pop(), None);
}

#[test]
fn test_duplicate_values() {
    let mut pq = PriorityQueue::new();

    for _ in 0..5 {
        pq.push(7);
    }

    assert_eq!(pq.len(), 5);

    for _ in 0..5 {
        assert_eq!(pq.pop(), Some(7));
    }

    assert!(pq.is_empty());
}

#[test]
fn test_already_sorted_ascending() {
    let mut pq = PriorityQueue::new();

    for i in 0..10 {
        pq.push(i);
    }

    for i in 0..10 {
        assert_eq!(pq.pop(), Some(i));
    }
}

#[test]
fn test_already_sorted_descending() {
    let mut pq = PriorityQueue::new();

    for i in (0..10).rev() {
        pq.push(i);
    }

    for i in 0..10 {
        assert_eq!(pq.pop(), Some(i));
    }
}

#[test]
fn test_large_dataset() {
    let mut pq = PriorityQueue::new();
    let size = 10_000;

    for i in 0..size {
        pq.push(i * 7 % size);
    }

    assert_eq!(pq.len(), size);

    let mut last = pq.pop().unwrap();
    let mut count = 1;

    while let Some(current) = pq.pop() {
        assert!(
            last <= current,
            "Heap property violated at position {}: {} > {}",
            count,
            last,
            current
        );
        last = current;
        count += 1;
    }

    assert_eq!(count, size);
}

#[test]
fn test_stress_alternating_operations() {
    let mut pq = PriorityQueue::new();

    for i in 0..1000 {
        pq.push(i);
        if i % 3 == 0 {
            pq.pop();
        }
    }

    let mut last = None;
    while let Some(current) = pq.pop() {
        if let Some(prev) = last {
            assert!(prev <= current, "Order violated");
        }
        last = Some(current);
    }
}

#[test]
fn test_default_trait() {
    let pq: PriorityQueue<i32> = Default::default();
    assert!(pq.is_empty());
    assert_eq!(pq.len(), 0);
}

#[test]
fn test_into_iter() {
    let mut pq = PriorityQueue::new();
    pq.push(5);
    pq.push(3);
    pq.push(7);
    pq.push(1);

    let sorted: Vec<i32> = pq.into_iter().collect();
    assert_eq!(sorted, vec![1, 3, 5, 7]);
}

#[test]
fn test_into_iter_for_loop() {
    let mut pq = PriorityQueue::new();
    for i in [10, 5, 15, 3, 7] {
        pq.push(i);
    }

    let mut result = Vec::new();
    for item in pq {
        result.push(item);
    }

    assert_eq!(result, vec![3, 5, 7, 10, 15]);
}

#[test]
fn test_from_vec() {
    let pq = PriorityQueue::from_vec(vec![5, 3, 7, 1, 9, 2]);

    assert_eq!(pq.len(), 6);
    assert_eq!(pq.peek(), Some(&1));
}

#[test]
fn test_from_vec_empty() {
    let pq: PriorityQueue<i32> = PriorityQueue::from_vec(vec![]);
    assert!(pq.is_empty());
}

#[test]
fn test_from_vec_single() {
    let pq = PriorityQueue::from_vec(vec![42]);
    assert_eq!(pq.peek(), Some(&42));
    assert_eq!(pq.len(), 1);
}

#[test]
fn test_from_vec_maintains_heap_property() {
    let pq = PriorityQueue::from_vec(vec![10, 5, 15, 3, 7, 12, 20, 1, 4]);

    let mut last = None;
    for item in pq {
        if let Some(prev) = last {
            assert!(prev <= item, "Heap property violated");
        }
        last = Some(item);
    }
}

#[test]
fn test_iterator_size_hint() {
    let mut pq = PriorityQueue::new();
    for i in 0..5 {
        pq.push(i);
    }

    let mut iter = pq.into_iter();
    assert_eq!(iter.len(), 5);

    iter.next();
    assert_eq!(iter.len(), 4);
}

#[test]
fn test_merge_two_queues() {
    let mut pq1 = PriorityQueue::new();
    pq1.push(5);
    pq1.push(3);
    pq1.push(7);

    let mut pq2 = PriorityQueue::new();
    pq2.push(2);
    pq2.push(8);
    pq2.push(1);

    pq1.merge(pq2);

    assert_eq!(pq1.len(), 6);
    assert_eq!(pq1.pop(), Some(1));
    assert_eq!(pq1.pop(), Some(2));
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(5));
    assert_eq!(pq1.pop(), Some(7));
    assert_eq!(pq1.pop(), Some(8));
}

#[test]
fn test_merge_empty_queues() {
    let mut pq1: PriorityQueue<i32> = PriorityQueue::new();
    let pq2: PriorityQueue<i32> = PriorityQueue::new();

    pq1.merge(pq2);
    assert!(pq1.is_empty());
}

#[test]
fn test_merge_with_empty() {
    let mut pq1 = PriorityQueue::new();
    pq1.push(5);
    pq1.push(3);

    let pq2: PriorityQueue<i32> = PriorityQueue::new();

    pq1.merge(pq2);

    assert_eq!(pq1.len(), 2);
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(5));
}

#[test]
fn test_merge_into_empty() {
    let mut pq1: PriorityQueue<i32> = PriorityQueue::new();

    let mut pq2 = PriorityQueue::new();
    pq2.push(5);
    pq2.push(3);

    pq1.merge(pq2);

    assert_eq!(pq1.len(), 2);
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(5));
}

#[test]
fn test_merge_maintains_heap_property() {
    let mut pq1 = PriorityQueue::new();
    for i in [10, 5, 15, 3] {
        pq1.push(i);
    }

    let mut pq2 = PriorityQueue::new();
    for i in [7, 12, 2, 8] {
        pq2.push(i);
    }

    pq1.merge(pq2);

    let mut last = None;
    while let Some(current) = pq1.pop() {
        if let Some(prev) = last {
            assert!(prev <= current, "Heap property violated after merge");
        }
        last = Some(current);
    }
}

#[test]
fn test_merge_large_queues() {
    let mut pq1 = PriorityQueue::new();
    for i in 0..500 {
        pq1.push(i * 2);
    }

    let mut pq2 = PriorityQueue::new();
    for i in 0..500 {
        pq2.push(i * 2 + 1);
    }

    pq1.merge(pq2);

    assert_eq!(pq1.len(), 1000);

    for i in 0..1000 {
        assert_eq!(pq1.pop(), Some(i));
    }
}

#[test]
fn test_merge_with_duplicates() {
    let mut pq1 = PriorityQueue::new();
    pq1.push(5);
    pq1.push(5);
    pq1.push(3);

    let mut pq2 = PriorityQueue::new();
    pq2.push(5);
    pq2.push(3);
    pq2.push(3);

    pq1.merge(pq2);

    assert_eq!(pq1.len(), 6);
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(3));
    assert_eq!(pq1.pop(), Some(5));
    assert_eq!(pq1.pop(), Some(5));
    assert_eq!(pq1.pop(), Some(5));
}
