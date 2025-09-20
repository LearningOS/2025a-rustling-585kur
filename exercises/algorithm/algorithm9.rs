/*
    heap
    This question requires you to implement a binary heap function
*/

use std::cmp::Ord;
use std::default::Default;

pub struct Heap<T>
where
    T: Default,
{
    count: usize,
    items: Vec<T>,
    comparator: fn(&T, &T) -> bool,
}

impl<T> Heap<T>
where
    T: Default,
{
    pub fn new(comparator: fn(&T, &T) -> bool) -> Self {
        Self {
            count: 0,
            items: vec![T::default()], // 索引0为占位符，元素从1开始
            comparator,
        }
    }

    pub fn len(&self) -> usize {
        self.count
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // 插入元素：加到末尾后上浮调整堆性质
    pub fn add(&mut self, value: T) {
        // 1. 新元素加入数组末尾（索引count+1）
        self.items.push(value);
        self.count += 1;

        // 2. 上浮调整：从新元素位置向上比较，符合条件则交换
        let mut curr_idx = self.count;
        while curr_idx > 1 {
            let parent_idx = self.parent_idx(curr_idx);
            // 若当前元素符合堆比较器（如min堆：curr < parent；max堆：curr > parent），则交换
            if (self.comparator)(&self.items[curr_idx], &self.items[parent_idx]) {
                self.items.swap(curr_idx, parent_idx);
                curr_idx = parent_idx; // 继续向上调整
            } else {
                break; // 满足堆性质，停止调整
            }
        }
    }

    fn parent_idx(&self, idx: usize) -> usize {
        idx / 2
    }

    fn children_present(&self, idx: usize) -> bool {
        self.left_child_idx(idx) <= self.count
    }

    fn left_child_idx(&self, idx: usize) -> usize {
        idx * 2
    }

    fn right_child_idx(&self, idx: usize) -> usize {
        self.left_child_idx(idx) + 1
    }

    // 找到符合堆性质的子节点（min堆找最小，max堆找最大）
    fn smallest_child_idx(&self, idx: usize) -> usize {
        let left_idx = self.left_child_idx(idx);
        let right_idx = self.right_child_idx(idx);

        // 若右子节点不存在，直接返回左子节点
        if right_idx > self.count {
            return left_idx;
        }

        // 比较左右子节点，返回符合比较器的那个（如min堆选更小的，max堆选更大的）
        if (self.comparator)(&self.items[left_idx], &self.items[right_idx]) {
            left_idx
        } else {
            right_idx
        }
    }
}

impl<T> Heap<T>
where
    T: Default + Ord,
{
    /// Create a new MinHeap
    pub fn new_min() -> Self {
        Self::new(|a, b| a < b)
    }

    /// Create a new MaxHeap
    pub fn new_max() -> Self {
        Self::new(|a, b| a > b)
    }
}

// 实现迭代器：每次弹出堆顶元素（符合LIFO的堆顶优先）
impl<T> Iterator for Heap<T>
where
    T: Default,
{
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.is_empty() {
            return None; // 堆空，返回None
        }

        // 1. 移除堆顶（索引1），并将最后一个元素移到堆顶（swap_remove高效）
        let top = self.items.swap_remove(1);
        self.count -= 1;

        // 2. 下沉调整：从堆顶向下比较，符合条件则交换
        let mut curr_idx = 1;
        while self.children_present(curr_idx) {
            let child_idx = self.smallest_child_idx(curr_idx);
            // 若子节点符合堆性质（如min堆：child < curr；max堆：child > curr），则交换
            if (self.comparator)(&self.items[child_idx], &self.items[curr_idx]) {
                self.items.swap(curr_idx, child_idx);
                curr_idx = child_idx; // 继续向下调整
            } else {
                break; // 满足堆性质，停止调整
            }
        }

        Some(top) // 返回弹出的堆顶元素
    }
}

pub struct MinHeap;

impl MinHeap {
    #[allow(clippy::new_ret_no_self)]
    pub fn new<T>() -> Heap<T>
    where
        T: Default + Ord,
    {
        Heap::new(|a, b| a < b)
    }
}

pub struct MaxHeap;

impl MaxHeap {
    #[allow(clippy::new_ret_no_self)]
    pub fn new<T>() -> Heap<T>
    where
        T: Default + Ord,
    {
        Heap::new(|a, b| a > b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_empty_heap() {
        let mut heap = MaxHeap::new::<i32>();
        assert_eq!(heap.next(), None);
    }

    #[test]
    fn test_min_heap() {
        let mut heap = MinHeap::new();
        heap.add(4);
        heap.add(2);
        heap.add(9);
        heap.add(11);
        assert_eq!(heap.len(), 4);
        assert_eq!(heap.next(), Some(2)); // 堆顶最小
        assert_eq!(heap.next(), Some(4)); // 调整后堆顶
        assert_eq!(heap.next(), Some(9));
        heap.add(1); // 插入更小元素，上浮到堆顶
        assert_eq!(heap.next(), Some(1));
    }

    #[test]
    fn test_max_heap() {
        let mut heap = MaxHeap::new();
        heap.add(4);
        heap.add(2);
        heap.add(9);
        heap.add(11);
        assert_eq!(heap.len(), 4);
        assert_eq!(heap.next(), Some(11)); // 堆顶最大
        assert_eq!(heap.next(), Some(9)); // 调整后堆顶
        assert_eq!(heap.next(), Some(4));
        heap.add(1); // 插入更小元素，下沉到末尾
        assert_eq!(heap.next(), Some(2));
    }
}
