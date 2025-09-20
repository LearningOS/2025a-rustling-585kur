/*
    binary_search tree
    This problem requires you to implement a basic interface for a binary tree
*/
use std::cmp::Ordering;
use std::fmt::Debug;

#[derive(Debug)]
struct TreeNode<T>
where
    T: Ord,
{
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

#[derive(Debug)]
struct BinarySearchTree<T>
where
    T: Ord,
{
    root: Option<Box<TreeNode<T>>>,
}

impl<T> TreeNode<T>
where
    T: Ord,
{
    fn new(value: T) -> Self {
        TreeNode {
            value,
            left: None,
            right: None,
        }
    }

    // 递归插入节点到当前子树
    fn insert(&mut self, value: T) {
        match value.cmp(&self.value) {
            // 插入值更小 → 左子树
            Ordering::Less => {
                if self.left.is_none() {
                    self.left = Some(Box::new(TreeNode::new(value)));
                } else {
                    self.left.as_mut().unwrap().insert(value);
                }
            }
            // 插入值更大 → 右子树
            Ordering::Greater => {
                if self.right.is_none() {
                    self.right = Some(Box::new(TreeNode::new(value)));
                } else {
                    self.right.as_mut().unwrap().insert(value);
                }
            }
            // 插入值相等 → 不重复插入
            Ordering::Equal => return,
        }
    }
}

impl<T> BinarySearchTree<T>
where
    T: Ord,
{
    fn new() -> Self {
        BinarySearchTree { root: None }
    }

    // 插入值到BST
    fn insert(&mut self, value: T) {
        if self.root.is_none() {
            // 根为空 → 直接创建根节点
            self.root = Some(Box::new(TreeNode::new(value)));
        } else {
            // 根不为空 → 调用根节点的insert方法递归插入
            if let Some(ref mut root_node) = self.root {
                root_node.insert(value);
            }
        }
    }

    // 搜索值是否在BST中
    fn search(&self, value: T) -> bool {
        // 递归搜索辅助函数
        fn search_node<T: Ord>(node: &Option<Box<TreeNode<T>>>, target: T) -> bool {
            match node {
                None => false, // 节点为空，未找到
                Some(ref node) => {
                    if target == node.value {
                        true // 找到目标值
                    } else if target < node.value {
                        search_node(&node.left, target) // 去左子树找
                    } else {
                        search_node(&node.right, target) // 去右子树找
                    }
                }
            }
        }
        search_node(&self.root, value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_insert_and_search() {
        let mut bst = BinarySearchTree::new();

        // 初始搜索不存在的值
        assert_eq!(bst.search(1), false);

        // 插入多个值
        bst.insert(5);
        bst.insert(3);
        bst.insert(7);
        bst.insert(2);
        bst.insert(4);

        // 搜索已插入的值
        assert_eq!(bst.search(5), true);
        assert_eq!(bst.search(3), true);
        assert_eq!(bst.search(7), true);
        assert_eq!(bst.search(2), true);
        assert_eq!(bst.search(4), true);

        // 搜索未插入的值
        assert_eq!(bst.search(1), false);
        assert_eq!(bst.search(6), false);
    }

    #[test]
    fn test_insert_duplicate() {
        let mut bst = BinarySearchTree::new();

        // 重复插入同一个值
        bst.insert(1);
        bst.insert(1);

        // 搜索该值应存在
        assert_eq!(bst.search(1), true);

        // 根节点应只有一个，且无左右子节点
        match bst.root {
            Some(ref node) => {
                assert!(node.left.is_none());
                assert!(node.right.is_none());
            }
            None => panic!("Root should not be None after insertion"),
        }
    }
}
