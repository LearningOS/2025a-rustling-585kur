/*
    graph
    This problem requires you to implement a basic graph function
*/

use std::collections::{HashMap, HashSet};
use std::fmt;

#[derive(Debug, Clone)]
pub struct NodeNotInGraph;
impl fmt::Display for NodeNotInGraph {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "accessing a node that is not in the graph")
    }
}

pub struct UndirectedGraph {
    adjacency_table: HashMap<String, Vec<(String, i32)>>,
}

impl Graph for UndirectedGraph {
    fn new() -> UndirectedGraph {
        UndirectedGraph {
            adjacency_table: HashMap::new(),
        }
    }

    fn adjacency_table_mutable(&mut self) -> &mut HashMap<String, Vec<(String, i32)>> {
        &mut self.adjacency_table
    }

    fn adjacency_table(&self) -> &HashMap<String, Vec<(String, i32)>> {
        &self.adjacency_table
    }

    // 无向图添加边：需为两个节点双向添加邻居（权重相同）
    fn add_edge(&mut self, edge: (&str, &str, i32)) {
        let (from, to, weight) = edge;
        // 确保两个节点都已存在（不存在则自动添加）
        self.add_node(from);
        self.add_node(to);

        // 转换为String（HashMap的key是String类型）
        let from_str = from.to_string();
        let to_str = to.to_string();
        let weight = weight;

        // 给「起点」的邻居列表添加「终点」
        self.adjacency_table_mutable()
            .get_mut(&from_str)
            .expect("节点应存在（已通过add_node确保）")
            .push((to_str.clone(), weight));

        // 给「终点」的邻居列表添加「起点」（无向边双向性）
        self.adjacency_table_mutable()
            .get_mut(&to_str)
            .expect("节点应存在（已通过add_node确保）")
            .push((from_str, weight));
    }
}

pub trait Graph {
    fn new() -> Self;
    fn adjacency_table_mutable(&mut self) -> &mut HashMap<String, Vec<(String, i32)>>;
    fn adjacency_table(&self) -> &HashMap<String, Vec<(String, i32)>>;

    // 添加节点：不存在则添加（返回true），已存在则忽略（返回false）
    fn add_node(&mut self, node: &str) -> bool {
        let node_str = node.to_string();
        let adj = self.adjacency_table_mutable();

        // 检查节点是否已存在
        if adj.contains_key(&node_str) {
            false // 已存在，返回false
        } else {
            adj.insert(node_str, Vec::new()); // 新增节点，邻居列表为空
            true // 新增成功，返回true
        }
    }

    // 关联方法：由具体图类型（如UndirectedGraph）实现
    fn add_edge(&mut self, edge: (&str, &str, i32));

    // 检查节点是否在图中
    fn contains(&self, node: &str) -> bool {
        self.adjacency_table().get(node).is_some()
    }

    // 获取所有节点
    fn nodes(&self) -> HashSet<&String> {
        self.adjacency_table().keys().collect()
    }

    // 获取所有边（无向图会包含双向边）
    fn edges(&self) -> Vec<(&String, &String, i32)> {
        let mut edges = Vec::new();
        for (from_node, from_neighbours) in self.adjacency_table() {
            for (to_node, weight) in from_neighbours {
                edges.push((from_node, to_node, *weight));
            }
        }
        edges
    }
}

#[cfg(test)]
mod test_undirected_graph {
    use super::Graph;
    use super::UndirectedGraph;

    #[test]
    fn test_add_edge() {
        let mut graph = UndirectedGraph::new();
        graph.add_edge(("a", "b", 5));
        graph.add_edge(("b", "c", 10));
        graph.add_edge(("c", "a", 7));

        let expected_edges = [
            (&String::from("a"), &String::from("b"), 5),
            (&String::from("b"), &String::from("a"), 5),
            (&String::from("c"), &String::from("a"), 7),
            (&String::from("a"), &String::from("c"), 7),
            (&String::from("b"), &String::from("c"), 10),
            (&String::from("c"), &String::from("b"), 10),
        ];

        // 验证所有预期的双向边都存在
        for edge in expected_edges.iter() {
            assert!(graph.edges().contains(edge), "边 {:?} 未在图中找到", edge);
        }
    }

    #[test]
    fn test_add_node() {
        let mut graph = UndirectedGraph::new();
        // 新增节点返回true
        assert!(graph.add_node("a"));
        // 重复添加返回false
        assert!(!graph.add_node("a"));
        // 验证节点存在
        assert!(graph.contains("a"));
        // 验证节点列表包含该节点
        assert!(graph.nodes().contains(&&String::from("a")));
    }
}
