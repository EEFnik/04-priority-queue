use priority_queue::PriorityQueue;
use proptest::prelude::*;

proptest! {
    #[test]
    fn prop_pop_returns_sorted_order(elements in prop::collection::vec(any::<i32>(), 0..100)) {
        let mut pq = PriorityQueue::new();

        for elem in &elements {
            pq.push(*elem);
        }

        let mut result = Vec::new();
        while let Some(elem) = pq.pop() {
            result.push(elem);
        }

        for i in 1..result.len() {
            prop_assert!(result[i - 1] <= result[i],
                "Elements not in sorted order: {:?} > {:?}",
                result[i - 1], result[i]
            );
        }

        let mut sorted_elements = elements.clone();
        sorted_elements.sort();
        prop_assert_eq!(result, sorted_elements);
    }
}

proptest! {
    #[test]
    fn prop_len_is_correct(elements in prop::collection::vec(any::<i32>(), 0..100)) {
        let mut pq = PriorityQueue::new();

        prop_assert_eq!(pq.len(), 0);
        prop_assert!(pq.is_empty());

        for (i, elem) in elements.iter().enumerate() {
            pq.push(*elem);
            prop_assert_eq!(pq.len(), i + 1);
            prop_assert!(!pq.is_empty());
        }

        let total = elements.len();
        for i in 0..total {
            prop_assert_eq!(pq.len(), total - i);
            pq.pop();
        }

        prop_assert_eq!(pq.len(), 0);
        prop_assert!(pq.is_empty());
    }
}

proptest! {
    #[test]
    fn prop_peek_returns_minimum(elements in prop::collection::vec(any::<i32>(), 1..100)) {
        let mut pq = PriorityQueue::new();

        for elem in &elements {
            pq.push(*elem);
        }

        let min = elements.iter().min().unwrap();
        prop_assert_eq!(pq.peek(), Some(min));

        prop_assert_eq!(pq.len(), elements.len());
    }
}

proptest! {
    #[test]
    fn prop_from_vec_equivalent_to_push(elements in prop::collection::vec(any::<i32>(), 0..100)) {
        let pq1 = PriorityQueue::from_vec(elements.clone());

        let mut pq2 = PriorityQueue::new();
        for elem in &elements {
            pq2.push(*elem);
        }

        let mut result1 = Vec::new();
        let mut result2 = Vec::new();

        for item in pq1 {
            result1.push(item);
        }

        for item in pq2 {
            result2.push(item);
        }

        prop_assert_eq!(result1, result2);
    }
}

proptest! {
    #[test]
    fn prop_into_iter_equivalent_to_pop(elements in prop::collection::vec(any::<i32>(), 0..100)) {
        let mut pq1 = PriorityQueue::new();
        let mut pq2 = PriorityQueue::new();

        for elem in &elements {
            pq1.push(*elem);
            pq2.push(*elem);
        }

        let result1: Vec<i32> = pq1.into_iter().collect();

        let mut result2 = Vec::new();
        while let Some(elem) = pq2.pop() {
            result2.push(elem);
        }

        prop_assert_eq!(result1, result2);
    }
}

proptest! {
    #[test]
    fn prop_merge_combines_correctly(
        elements1 in prop::collection::vec(any::<i32>(), 0..50),
        elements2 in prop::collection::vec(any::<i32>(), 0..50)
    ) {
        let mut pq1 = PriorityQueue::new();
        let mut pq2 = PriorityQueue::new();

        for elem in &elements1 {
            pq1.push(*elem);
        }

        for elem in &elements2 {
            pq2.push(*elem);
        }

        let total_len = elements1.len() + elements2.len();

        pq1.merge(pq2);

        prop_assert_eq!(pq1.len(), total_len);

        let mut result = Vec::new();
        while let Some(elem) = pq1.pop() {
            result.push(elem);
        }

        for i in 1..result.len() {
            prop_assert!(result[i - 1] <= result[i]);
        }

        let mut all_elements = elements1.clone();
        all_elements.extend(elements2);
        all_elements.sort();

        prop_assert_eq!(result, all_elements);
    }
}

proptest! {
    #[test]
    fn prop_heap_property_maintained(
        operations in prop::collection::vec(
            prop_oneof![
                any::<i32>().prop_map(Op::Push),
                Just(Op::Pop),
            ],
            0..100
        )
    ) {
        let mut pq = PriorityQueue::new();

        for op in operations {
            match op {
                Op::Push(value) => pq.push(value),
                Op::Pop => { pq.pop(); },
            }

            if !pq.is_empty() {
                let pq_clone = pq.clone();
                let mut result = Vec::new();
                for item in pq_clone {
                    result.push(item);
                }

                for i in 1..result.len() {
                    prop_assert!(result[i - 1] <= result[i],
                        "Heap property violated after operation"
                    );
                }
            }
        }
    }
}

#[derive(Debug, Clone)]
enum Op {
    Push(i32),
    Pop,
}

proptest! {
    #[test]
    fn prop_duplicates_handled_correctly(
        value in any::<i32>(),
        count in 1usize..20
    ) {
        let mut pq = PriorityQueue::new();

        for _ in 0..count {
            pq.push(value);
        }

        prop_assert_eq!(pq.len(), count);

        for _ in 0..count {
            prop_assert_eq!(pq.pop(), Some(value));
        }

        prop_assert!(pq.is_empty());
    }
}

proptest! {
    #[test]
    fn prop_empty_operations_safe(count in 0usize..20) {
        let mut pq: PriorityQueue<i32> = PriorityQueue::new();

        for _ in 0..count {
            prop_assert_eq!(pq.pop(), None);
        }

        for _ in 0..count {
            prop_assert_eq!(pq.peek(), None);
        }

        prop_assert_eq!(pq.len(), 0);
        prop_assert!(pq.is_empty());
    }
}
