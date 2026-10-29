//! Bug 03: compiles, test fails: memory is leaked.
//!
//! `Rc` frees its value when the strong count reaches zero. A parent that
//! owns its children (`Rc`) and children that own their parent (`Rc`) keep
//! each other alive forever: a cycle the GC would collect, but reference
//! counting can't. Back-pointers should be `Weak`.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

pub struct Folder {
    pub name: String,
    pub parent: RefCell<Option<Weak<Folder>>>,
    pub children: RefCell<Vec<Rc<Folder>>>,
}

impl Folder {
    pub fn new(name: &str) -> Rc<Folder> {
        Rc::new(Folder { name: name.into(), parent: RefCell::new(None), children: RefCell::new(vec![]) })
    }

    pub fn add_child(parent: &Rc<Folder>, child: Rc<Folder>) {
        *child.parent.borrow_mut() = Some(Rc::downgrade(parent));
        parent.children.borrow_mut().push(child);
    }

    pub fn parent_name(&self) -> Option<String> {
        self.parent.borrow().as_ref()?.upgrade().map(|p| p.name.clone())
    }
}

#[test]
fn no_leak() {
    let root = Folder::new("root");
    let docs = Folder::new("docs");
    Folder::add_child(&root, Rc::clone(&docs));
    assert_eq!(docs.parent_name().as_deref(), Some("root"));

    let watch: Weak<Folder> = Rc::downgrade(&root);
    drop(root);
    drop(docs);
    assert!(watch.upgrade().is_none(), "root is still alive: there's a reference cycle");
}
