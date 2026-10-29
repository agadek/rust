//! Implementation exercises for step 09: `Box`, `Rc`, `RefCell`, `Weak`, and
//! the arena pattern.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;

// ---------------------------------------------------------------------------
// 1. A Scala-style persistent List with structural sharing, via Rc.
//
// `val xs = 1 :: 2 :: Nil; val ys = 0 :: xs` shares `xs` as the tail of `ys`.
// Rust needs `Rc` so that several lists can co-own one tail.
// ---------------------------------------------------------------------------

#[derive(Debug)]
struct Node<T> {
    value: T,
    next: Option<Rc<Node<T>>>,
}

#[derive(Debug)]
pub struct PList<T> {
    head: Option<Rc<Node<T>>>,
}

// Not derived: `#[derive(Clone)]` would demand `T: Clone`, but cloning a
// PList only clones an `Rc` pointer, never a `T`.
impl<T> Clone for PList<T> {
    fn clone(&self) -> Self {
        PList { head: self.head.clone() }
    }
}

impl<T> PList<T> {
    pub fn empty() -> Self {
        PList { head: None }
    }

    /// Returns a new list `value :: self`. `self` is unchanged and shared.
    pub fn prepend(&self, value: T) -> PList<T> {
        PList { head: Some(Rc::new(Node { value, next: self.head.clone() })) }
    }

    pub fn head(&self) -> Option<&T> {
        self.head.as_ref().map(|n| &n.value)
    }

    /// The list without its first element (shares nodes, O(1)).
    pub fn tail(&self) -> PList<T> {
        PList { head: self.head.as_ref().and_then(|n| n.next.clone()) }
    }

    pub fn iter(&self) -> PListIter<'_, T> {
        PListIter { next: self.head.as_deref() }
    }

    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// True if both lists start at the very same node (shared, not just equal).
    pub fn shares_head_with(&self, other: &PList<T>) -> bool {
        match (&self.head, &other.head) {
            (Some(a), Some(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

pub struct PListIter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<'a, T> Iterator for PListIter<'a, T> {
    type Item = &'a T;
    fn next(&mut self) -> Option<&'a T> {
        let node = self.next?;
        self.next = node.next.as_deref();
        Some(&node.value)
    }
}

// ---------------------------------------------------------------------------
// 2. A binary search tree with Box.
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct Bst {
    root: Option<Box<BstNode>>,
}

#[derive(Debug)]
struct BstNode {
    value: i32,
    left: Option<Box<BstNode>>,
    right: Option<Box<BstNode>>,
}

impl Bst {
    /// Inserts `value`; returns false if it was already present.
    /// Hint: walk down with a `&mut Option<Box<BstNode>>` cursor:
    /// `let mut slot = &mut self.root; while let Some(node) = slot { slot = ... }`
    pub fn insert(&mut self, value: i32) -> bool {
        let mut slot = &mut self.root;
        while let Some(node) = slot {
            if value == node.value {
                return false;
            }
            slot = if value < node.value { &mut node.left } else { &mut node.right };
        }
        *slot = Some(Box::new(BstNode { value, left: None, right: None }));
        true
    }

    pub fn contains(&self, value: i32) -> bool {
        let mut cur = &self.root;
        while let Some(node) = cur {
            if value == node.value {
                return true;
            }
            cur = if value < node.value { &node.left } else { &node.right };
        }
        false
    }

    /// Values in sorted order. A recursive helper fn is fine.
    pub fn in_order(&self) -> Vec<i32> {
        fn walk(n: &Option<Box<BstNode>>, out: &mut Vec<i32>) {
            if let Some(node) = n {
                walk(&node.left, out);
                out.push(node.value);
                walk(&node.right, out);
            }
        }
        let mut out = Vec::new();
        walk(&self.root, &mut out);
        out
    }

    pub fn height(&self) -> usize {
        fn h(n: &Option<Box<BstNode>>) -> usize {
            n.as_ref().map_or(0, |node| 1 + h(&node.left).max(h(&node.right)))
        }
        h(&self.root)
    }
}

// ---------------------------------------------------------------------------
// 3. Shared mutable state in one thread: Rc<RefCell<T>>.
// ---------------------------------------------------------------------------

/// A logger whose clones all append to the same buffer, like several
/// components holding a reference to one mutable Scala object.
#[derive(Clone, Default)]
pub struct SharedLog {
    lines: Rc<RefCell<Vec<String>>>,
}

impl SharedLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Note `&self`, not `&mut self`: RefCell provides the mutability.
    pub fn log(&self, line: &str) {
        self.lines.borrow_mut().push(line.to_string());
    }

    pub fn lines(&self) -> Vec<String> {
        self.lines.borrow().clone()
    }

    /// How many `SharedLog` handles point at this buffer.
    pub fn handles(&self) -> usize {
        Rc::strong_count(&self.lines)
    }
}

// ---------------------------------------------------------------------------
// 4. The arena pattern: a graph with indices instead of pointers.
//
// Cyclic graphs with Rc/RefCell/Weak are painful. Store nodes in a Vec and
// refer to them by index. No lifetimes, no reference counting, cache-friendly.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(usize);

#[derive(Debug, Default)]
pub struct Graph {
    names: Vec<String>,
    edges: Vec<Vec<NodeId>>,
}

impl Graph {
    pub fn add_node(&mut self, name: &str) -> NodeId {
        self.names.push(name.to_string());
        self.edges.push(Vec::new());
        NodeId(self.names.len() - 1)
    }

    /// Directed edge `from -> to`.
    pub fn add_edge(&mut self, from: NodeId, to: NodeId) {
        self.edges[from.0].push(to);
    }

    pub fn name(&self, id: NodeId) -> &str {
        &self.names[id.0]
    }

    /// Breadth-first order of node names reachable from `start`, visiting
    /// neighbours in insertion order.
    pub fn bfs(&self, start: NodeId) -> Vec<&str> {
        let mut seen = vec![false; self.names.len()];
        let mut queue = VecDeque::from([start]);
        seen[start.0] = true;
        let mut out = Vec::new();
        while let Some(id) = queue.pop_front() {
            out.push(self.name(id));
            for &next in &self.edges[id.0] {
                if !seen[next.0] {
                    seen[next.0] = true;
                    queue.push_back(next);
                }
            }
        }
        out
    }

    /// Number of edges on the shortest path, or `None` if unreachable.
    pub fn distance(&self, from: NodeId, to: NodeId) -> Option<usize> {
        let mut dist = vec![None; self.names.len()];
        dist[from.0] = Some(0);
        let mut queue = VecDeque::from([from]);
        while let Some(id) = queue.pop_front() {
            let d = dist[id.0]?;
            if id == to {
                return Some(d);
            }
            for &next in &self.edges[id.0] {
                if dist[next.0].is_none() {
                    dist[next.0] = Some(d + 1);
                    queue.push_back(next);
                }
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn persistent_list() {
        let xs = PList::empty().prepend(3).prepend(2).prepend(1);
        let ys = xs.prepend(0);
        let zs = xs.prepend(100);
        assert_eq!(xs.iter().copied().collect::<Vec<_>>(), vec![1, 2, 3]);
        assert_eq!(ys.iter().copied().collect::<Vec<_>>(), vec![0, 1, 2, 3]);
        assert_eq!(zs.head(), Some(&100));
        assert!(ys.tail().shares_head_with(&xs), "tail must be shared, not copied");
        assert!(zs.tail().shares_head_with(&ys.tail()));
        assert_eq!(xs.len(), 3);
        assert!(PList::<i32>::empty().tail().is_empty());
    }

    #[test]
    fn list_of_non_clone_values() {
        struct NotClone(u8);
        let l = PList::empty().prepend(NotClone(1));
        let l2 = l.clone();
        assert_eq!(l2.head().map(|n| n.0), Some(1));
    }

    #[test]
    fn bst() {
        let mut t = Bst::default();
        for v in [5, 3, 8, 1, 4, 9] {
            assert!(t.insert(v));
        }
        assert!(!t.insert(4));
        assert!(t.contains(4));
        assert!(!t.contains(7));
        assert_eq!(t.in_order(), vec![1, 3, 4, 5, 8, 9]);
        assert_eq!(t.height(), 3);
    }

    #[test]
    fn shared_log() {
        let a = SharedLog::new();
        let b = a.clone();
        a.log("from a");
        b.log("from b");
        assert_eq!(a.lines(), vec!["from a", "from b"]);
        assert_eq!(a.handles(), 2);
        drop(b);
        assert_eq!(a.handles(), 1);
    }

    #[test]
    fn graph() {
        let mut g = Graph::default();
        let a = g.add_node("a");
        let b = g.add_node("b");
        let c = g.add_node("c");
        let d = g.add_node("d");
        let e = g.add_node("e");
        g.add_edge(a, b);
        g.add_edge(a, c);
        g.add_edge(b, d);
        g.add_edge(c, d);
        g.add_edge(d, a); // cycle: fine with indices
        assert_eq!(g.bfs(a), vec!["a", "b", "c", "d"]);
        assert_eq!(g.distance(a, d), Some(2));
        assert_eq!(g.distance(d, c), Some(2));
        assert_eq!(g.distance(a, e), None);
        assert_eq!(g.distance(e, e), Some(0));
    }
}
