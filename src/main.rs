use priority_queue::PriorityQueue;
use std::cmp::Ordering;

fn example1_basic_numbers() {
    println!("_______________________Ex_1_______________________");
    let mut pq = PriorityQueue::new();
    println!("Add numbers in random order:");
    let numbers = vec![5, 3, 7, 1, 9, 2, 8, 4, 6];

    for num in &numbers {
        pq.push(*num);
        println!("{} ", num);
    }
    println!("\n");

    println!("Extract in sorted order");
    let mut result = Vec::new();
    while let Some(num) = pq.pop() {
        print!("{} ", num);
        result.push(num);
    }
    println!("{}\n", pq);

    let mut sorted = numbers.clone();
    sorted.sort();
    assert_eq!(result, sorted, "Error: wrong order");
    println!("The first example is completed")
}

fn example2_strings() {
    println!("_______________________Ex_2_______________________");
    let mut pq = PriorityQueue::new();
    let words = vec!["zebra", "apple", "mango", "banana", "cherry", "date"];

    println!("Add words");
    for word in &words {
        pq.push(word.to_string());
        println!(" + {}", word)
    }
    println!("{}\n", pq);

    println!("In alphabetical order");
    while let Some(word) = pq.pop() {
        println!(" + {}", word);
    }
    println!()
}

#[derive(Debug, Eq, PartialEq)]
struct Task {
    name: String,
    priority: u8,
}

impl Ord for Task {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority.cmp(&other.priority)
    }
}

impl PartialOrd for Task {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn example3_task_scheduler() {
    println!("_______________________Ex_3_______________________");
    let mut scheduler = PriorityQueue::new();
    println!("Add tasks:");
    let tasks = vec![
        Task {
            name: "Send email".into(),
            priority: 3,
        },
        Task {
            name: "Fix critical bug".into(),
            priority: 1,
        },
        Task {
            name: "Coffee break".into(),
            priority: 5,
        },
        Task {
            name: "Client meeting".into(),
            priority: 2,
        },
        Task {
            name: "Update documentation".into(),
            priority: 4,
        },
    ];

    for task in tasks {
        println!(" + {} (priority: {})", task.name, task.priority);
        scheduler.push(task);
    }
    println!();

    println!("Processing task by priority");
    let mut order = 1;

    while let Some(task) = scheduler.pop() {
        println!(" {}. {} (priority: {})", order, task.name, task.priority);
        order += 1
    }
    println!();
}

#[derive(Debug, PartialEq, Eq)]
struct Node {
    id: usize,
    distance: usize,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        self.distance.cmp(&other.distance)
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn example4_dijkstra_simulation() {
    println!("_______________________Ex_4_______________________");

    println!("Graph of cities:");
    println!("     A --4-- B");
    println!("     |       |");
    println!("     2       1");
    println!("     |       |");
    println!("     C --5-- D");
    println!();

    let mut pq = PriorityQueue::new();

    println!("Finding the shortest path from A:");
    pq.push(Node { id: 0, distance: 0 });
    println!("  + Node A (distance: 0)");

    pq.push(Node { id: 1, distance: 4 });
    println!("  + Node B (distance: 4)");

    pq.push(Node { id: 2, distance: 2 });
    println!("  + Node C (distance: 2)");

    pq.push(Node { id: 3, distance: 7 });
    println!("  + Node D (distance: 7)");

    pq.push(Node { id: 1, distance: 3 });
    println!("  + Node B (updated distance: 3)");
    println!();

    println!("Processing nodes in order of increasing distance:");
    let node_names = ["A", "B", "C", "D"];

    while let Some(node) = pq.pop() {
        let name = if node.id < node_names.len() {
            node_names[node.id]
        } else {
            "?"
        };

        println!("  ->  Node {} (distance: {})", name, node.distance);
    }
    println!();
}

fn example5_performance() {
    println!("_______________________Ex_5_______________________");
    use std::time::Instant;
    let sizes = vec![100, 1_000, 10_000];
    for size in sizes {
        let mut pq = PriorityQueue::new();
        let start = Instant::now();
        for i in (0..size).rev() {
            pq.push(i);
        }
        let push_time = start.elapsed();

        let start = Instant::now();
        while pq.pop().is_some() {}
        let pop_time = start.elapsed();

        println!("Size: {} elements", size);
        println!("Push {} elements: {:?}", size, push_time);
        println!("Pop {} elements: {:?}", size, pop_time);

        println!("{}", pq);
    }
    println!("All done");
}

fn example6_iterator_and_from_vec() {
    println!("_______________________Ex_6_______________________");
    let vec = vec![10, 5, 15, 3, 7, 12, 20, 1, 4];
    println!("Input: {:?}", vec);

    let pq = PriorityQueue::from_vec(vec);
    println!("Created queue: {}\n", pq);
    println!("Iterating with for loop:");
    for (i, item) in pq.into_iter().enumerate() {
        println!("  {}. {}", i + 1, item);
    }
    println!();

    let mut pq = PriorityQueue::new();
    for i in [5, 3, 7, 1, 9, 2, 8, 4, 6] {
        pq.push(i);
    }

    let sum: i32 = pq.clone().into_iter().sum();
    println!("Sum of all elements: {}", sum);

    let count = pq.clone().into_iter().count();
    println!("Count: {}", count);

    let first_three: Vec<i32> = pq.into_iter().take(3).collect();
    println!("First three: {:?}\n", first_three);

    println!("\nMerge Example");
    let mut pq1 = PriorityQueue::new();
    for i in [10, 5, 15] {
        pq1.push(i);
    }
    println!("Queue 1: {}", pq1);

    let mut pq2 = PriorityQueue::new();
    for i in [3, 8, 1] {
        pq2.push(i);
    }
    println!("Queue 2: {}", pq2);

    pq1.merge(pq2);
    println!("After merge: {}", pq1);

    println!("Elements in order:");
    for (i, item) in pq1.into_iter().enumerate() {
        println!("  {}. {}", i + 1, item);
    }
    println!();
}

fn main() {
    println!("\n|-------------------------------------------------|");
    println!("|               PRIORITY QUEUE                     |");
    println!("|__________________________________________________|\n");

    example1_basic_numbers();
    example2_strings();
    example3_task_scheduler();
    example4_dijkstra_simulation();
    example5_performance();
    example6_iterator_and_from_vec();

    println!("\n|--------------------------------------------------|");
    println!("|                    END                           |");
    println!("|__________________________________________________|\n");
}
