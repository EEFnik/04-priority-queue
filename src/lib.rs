//! # Priority Queue (Min-Heap)
//!
//! A generic priority queue implementation using a binary min-heap.
//!
//! ## Example
//!
//! ```
//! use priority_queue::PriorityQueue;
//!
//! let mut pq = PriorityQueue::new();
//! pq.push(5);
//! pq.push(3);
//! pq.push(7);
//!
//! assert_eq!(pq.pop(), Some(3));  // Minimum element
//! assert_eq!(pq.pop(), Some(5));
//! assert_eq!(pq.pop(), Some(7));
//! ```

/// A priority queue implemented with a binary min-heap.
///
/// This will be a min-heap - the smallest element will always be at the front.
///
/// # Examples
///
/// ```
/// use priority_queue::PriorityQueue;
///
/// let mut pq = PriorityQueue::new();
/// pq.push(5);
/// pq.push(1);
/// pq.push(3);
///
/// assert_eq!(pq.peek(), Some(&1));
/// assert_eq!(pq.pop(), Some(1));
/// ```
pub struct PriorityQueue<T> {
    heap: Vec<T>,
}

impl<T: Ord> PriorityQueue<T> {
    /// Creates a new empty priority queue.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let pq: PriorityQueue<i32> = PriorityQueue::new();
    /// assert!(pq.is_empty());
    /// ```
    pub fn new() -> Self {
        PriorityQueue { heap: Vec::new() }
    }

    /// Adds an element to the priority queue.
    ///
    /// # Time Complexity
    ///
    /// O(log n) where n is the number of elements in the queue.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// pq.push(5);
    /// pq.push(3);
    /// assert_eq!(pq.len(), 2);
    /// ```
    pub fn push(&mut self, item: T) {
        self.heap.push(item);

        let index = self.heap.len() - 1;
        self.bubble_up(index);
    }

    /// Removes and returns the element with the highest priority (smallest value).
    ///
    /// Returns `None` if the queue is empty.
    ///
    /// # Time Complexity
    ///
    /// O(log n) where n is the number of elements in the queue.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// pq.push(5);
    /// pq.push(3);
    ///
    /// assert_eq!(pq.pop(), Some(3));  // Minimum
    /// assert_eq!(pq.pop(), Some(5));
    /// assert_eq!(pq.pop(), None);     // Empty
    /// ```
    pub fn pop(&mut self) -> Option<T> {
        if self.heap.is_empty() {
            return None;
        }

        if self.heap.len() == 1 {
            return self.heap.pop();
        }

        let min = self.heap.swap_remove(0);
        self.bubble_down(0);
        Some(min)
    }

    /// Returns a reference to the element with the highest priority without removing it.
    ///
    /// Returns `None` if the queue is empty.
    ///
    /// # Time Complexity
    ///
    /// O(1)
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// pq.push(5);
    /// pq.push(3);
    ///
    /// assert_eq!(pq.peek(), Some(&3));
    /// assert_eq!(pq.len(), 2);  // Not removed
    /// ```
    pub fn peek(&self) -> Option<&T> {
        if self.heap.is_empty() {
            None
        } else {
            self.heap.first()
        }
    }

    /// Returns the number of elements in the priority queue.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// assert_eq!(pq.len(), 0);
    ///
    /// pq.push(1);
    /// assert_eq!(pq.len(), 1);
    /// ```
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Returns `true` if the priority queue contains no elements.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// assert!(pq.is_empty());
    ///
    /// pq.push(1);
    /// assert!(!pq.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Creates a priority queue from a vector using the heapify algorithm.
    ///
    /// This is more efficient than pushing elements one by one.
    ///
    /// # Time Complexity
    ///
    /// O(n) where n is the number of elements in the vector.
    /// This is faster than n × push operations which would be O(n log n).
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let pq = PriorityQueue::from_vec(vec![5, 3, 7, 1, 9]);
    ///
    /// assert_eq!(pq.len(), 5);
    /// assert_eq!(pq.peek(), Some(&1));
    /// ```
    pub fn from_vec(vec: Vec<T>) -> Self {
        let mut pq = PriorityQueue { heap: vec };
        if pq.heap.len() > 1 {
            let start = (pq.heap.len() / 2).saturating_sub(1);
            for i in (0..=start).rev() {
                pq.bubble_down(i);
            }
        }
        pq
    }

    /// Merges another priority queue into this one.
    ///
    /// All elements from `other` will be added to this queue.
    /// The `other` queue will be consumed.
    ///
    /// # Time Complexity
    ///
    /// O(n) where n is the total number of elements in both queues.
    /// This uses the heapify algorithm which is more efficient than
    /// pushing elements one by one (which would be O(m log n) where m
    /// is the size of the other queue).
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq1 = PriorityQueue::new();
    /// pq1.push(5);
    /// pq1.push(3);
    ///
    /// let mut pq2 = PriorityQueue::new();
    /// pq2.push(7);
    /// pq2.push(1);
    ///
    /// pq1.merge(pq2);
    ///
    /// assert_eq!(pq1.len(), 4);
    /// assert_eq!(pq1.pop(), Some(1));  // Minimum from both
    /// ```
    pub fn merge(&mut self, other: PriorityQueue<T>) {
        self.heap.extend(other.heap);
        if self.heap.len() > 1 {
            let start = (self.heap.len() / 2).saturating_sub(1);
            for i in (0..=start).rev() {
                self.bubble_down(i);
            }
        }
    }

    fn bubble_up(&mut self, mut index: usize) {
        while index > 0 {
            let parent_idx = Self::parent_index(index);

            if self.heap[index] < self.heap[parent_idx] {
                self.heap.swap(index, parent_idx);

                index = parent_idx;
            } else {
                break;
            }
        }
    }

    fn bubble_down(&mut self, mut index: usize) {
        let len = self.heap.len();

        loop {
            let left_idx = Self::left_child_index(index);
            let right_idx = Self::right_child_index(index);
            let mut smallest = index;

            if left_idx < len && self.heap[left_idx] < self.heap[smallest] {
                smallest = left_idx;
            }

            if right_idx < len && self.heap[right_idx] < self.heap[smallest] {
                smallest = right_idx;
            }

            if smallest == index {
                break;
            }

            self.heap.swap(index, smallest);
            index = smallest;
        }
    }

    fn parent_index(index: usize) -> usize {
        (index - 1) / 2
    }

    fn left_child_index(index: usize) -> usize {
        index * 2 + 1
    }

    fn right_child_index(index: usize) -> usize {
        2 * index + 2
    }
}

impl<T: Ord> Default for PriorityQueue<T> {
    fn default() -> Self {
        Self::new()
    }
}

use std::fmt;
impl<T: Ord + fmt::Display> fmt::Display for PriorityQueue<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "PriorityQueue[")?;
        for (i, item) in self.heap.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", item)?;
        }
        write!(f, "] (size: {})", self.len())
    }
}

pub struct IntoIter<T: Ord> {
    queue: PriorityQueue<T>,
}

impl<T: Ord> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.queue.pop()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let len = self.queue.len();
        (len, Some(len))
    }
}

impl<T: Ord + Clone> Clone for PriorityQueue<T> {
    fn clone(&self) -> Self {
        PriorityQueue {
            heap: self.heap.clone(),
        }
    }
}

impl<T: Ord> IntoIterator for PriorityQueue<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    /// Converts the priority queue into an iterator that yields elements in order.
    ///
    /// # Examples
    ///
    /// ```
    /// use priority_queue::PriorityQueue;
    ///
    /// let mut pq = PriorityQueue::new();
    /// pq.push(5);
    /// pq.push(3);
    /// pq.push(7);
    ///
    /// let sorted: Vec<i32> = pq.into_iter().collect();
    /// assert_eq!(sorted, vec![3, 5, 7]);
    /// ```
    fn into_iter(self) -> Self::IntoIter {
        IntoIter { queue: self }
    }
}

impl<T: Ord> ExactSizeIterator for IntoIter<T> {
    fn len(&self) -> usize {
        self.queue.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_is_empty() {
        let pq: PriorityQueue<i32> = PriorityQueue::new();
        assert!(pq.is_empty());
        assert_eq!(pq.len(), 0);
    }

    #[test]
    fn test_parent_index() {
        assert_eq!(PriorityQueue::<i32>::parent_index(1), 0);
        assert_eq!(PriorityQueue::<i32>::parent_index(2), 0);
        assert_eq!(PriorityQueue::<i32>::parent_index(3), 1);
    }

    #[test]
    fn test_child_indices() {
        assert_eq!(PriorityQueue::<i32>::left_child_index(0), 1);
        assert_eq!(PriorityQueue::<i32>::right_child_index(0), 2);
    }

    #[test]
    fn test_push_single() {
        let mut pq = PriorityQueue::new();
        pq.push(5);
        assert_eq!(pq.len(), 1);
        assert!(!pq.is_empty());
    }

    #[test]
    fn test_peek_doesnt_remove() {
        let mut pq = PriorityQueue::new();
        pq.push(3);
        assert_eq!(pq.peek(), Some(&3));
        assert_eq!(pq.peek(), Some(&3));
        assert_eq!(pq.len(), 1);
    }
}
