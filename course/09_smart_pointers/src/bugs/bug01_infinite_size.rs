//! Bug 01: error[E0072]: recursive type `Tree` has infinite size.
//!
//! A Scala `case class Node(left: Tree, right: Tree)` holds *references*
//! (everything on the JVM is a pointer). A Rust struct holds its fields
//! *inline*, so a `Tree` containing a `Tree` would be infinitely large. Put
//! the recursive part behind a pointer: `Box`.

#[derive(Debug)]
pub enum Tree {
    Leaf(i32),
    Node(Box<Tree>, Box<Tree>),
}

pub fn sum(t: &Tree) -> i32 {
    match t {
        Tree::Leaf(v) => *v,
        Tree::Node(l, r) => sum(l) + sum(r),
    }
}

#[test]
fn sums() {
    let t = Tree::Node(Box::new(Tree::Leaf(1)), Box::new(Tree::Node(Box::new(Tree::Leaf(2)), Box::new(Tree::Leaf(3)))));
    assert_eq!(sum(&t), 6);
}
