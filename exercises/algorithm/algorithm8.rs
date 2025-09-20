/*
    queue
    This question requires you to use queues to implement the functionality of the stack
*/

#[derive(Debug)]
pub struct Queue<T> {
    elements: Vec<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Queue<T> {
        Queue {
            elements: Vec::new(),
        }
    }

    pub fn enqueue(&mut self, value: T) {
        self.elements.push(value)
    }

    pub fn dequeue(&mut self) -> Result<T, &str> {
        if !self.elements.is_empty() {
            Ok(self.elements.remove(0usize))
        } else {
            Err("Queue is empty")
        }
    }

    pub fn peek(&self) -> Result<&T, &str> {
        match self.elements.first() {
            Some(value) => Ok(value),
            None => Err("Queue is empty"),
        }
    }

    pub fn size(&self) -> usize {
        self.elements.len()
    }

    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Queue<T> {
        Queue {
            elements: Vec::new(),
        }
    }
}

pub struct myStack<T> {
    q1: Queue<T>, // 主队列：主要存储元素
    q2: Queue<T>, // 临时队列：弹出元素时作为缓冲区
}

impl<T> myStack<T> {
    pub fn new() -> Self {
        Self {
            q1: Queue::<T>::new(),
            q2: Queue::<T>::new(),
        }
    }

    // 压栈：将元素加入非空的主队列（保证始终只有一个队列有元素）
    pub fn push(&mut self, elem: T) {
        if !self.q1.is_empty() {
            self.q1.enqueue(elem);
        } else {
            self.q2.enqueue(elem);
        }
    }

    // 弹栈：将主队列除最后一个元素外，全部转移到临时队列，弹出最后一个元素（模拟栈顶）
    pub fn pop(&mut self) -> Result<T, &str> {
        if self.is_empty() {
            return Err("Stack is empty");
        }

        // 确定“主队列”（有元素）和“临时队列”（空）
        let (mut main_q, mut temp_q) = if !self.q1.is_empty() {
            (&mut self.q1, &mut self.q2)
        } else {
            (&mut self.q2, &mut self.q1)
        };

        // 转移主队列元素到临时队列，只留最后一个（栈顶）
        while main_q.size() > 1 {
            // 逻辑上主队列非空，dequeue不会失败，可安全unwrap
            let val = main_q.dequeue().unwrap();
            temp_q.enqueue(val);
        }

        // 弹出主队列最后一个元素（即栈顶）
        main_q.dequeue()
    }

    // 判空：两个队列都为空时，栈为空
    pub fn is_empty(&self) -> bool {
        self.q1.is_empty() && self.q2.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_queue() {
        let mut s = myStack::<i32>::new();
        assert_eq!(s.pop(), Err("Stack is empty"));
        s.push(1);
        s.push(2);
        s.push(3);
        assert_eq!(s.pop(), Ok(3)); // 栈顶是最后push的3
        assert_eq!(s.pop(), Ok(2)); // 栈顶变为2
        s.push(4);
        s.push(5);
        assert_eq!(s.is_empty(), false);
        assert_eq!(s.pop(), Ok(5)); // 栈顶是5
        assert_eq!(s.pop(), Ok(4)); // 栈顶是4
        assert_eq!(s.pop(), Ok(1)); // 栈顶是1
        assert_eq!(s.pop(), Err("Stack is empty"));
        assert_eq!(s.is_empty(), true);
    }
}
