//! Worked example 03: arenas and indices instead of pointer graphs.
//!
//! Run it:   cargo run -p step09_smart_pointers --example ex03_arenas_and_indices
//!
//! In Scala you'd model an org chart with objects pointing at each other.
//! In Rust, mutable object graphs with cycles via `Rc<RefCell<..>>` + `Weak`
//! work but are verbose and error-prone. The idiomatic alternative: store all
//! nodes in a `Vec` (the arena) and refer to them by index. ECS game engines,
//! compilers (rustc itself) and graph libraries (petgraph) all do this.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EmpId(usize); // newtype: you can't mix it up with other indices

#[derive(Debug)]
struct Employee {
    name: String,
    manager: Option<EmpId>,
    reports: Vec<EmpId>,
}

#[derive(Debug, Default)]
struct Org {
    people: Vec<Employee>,
}

impl Org {
    fn hire(&mut self, name: &str, manager: Option<EmpId>) -> EmpId {
        let id = EmpId(self.people.len());
        self.people.push(Employee { name: name.into(), manager, reports: vec![] });
        if let Some(m) = manager {
            self.people[m.0].reports.push(id); // mutate another node: just an index
        }
        id
    }

    fn get(&self, id: EmpId) -> &Employee {
        &self.people[id.0]
    }

    fn chain_of_command(&self, mut id: EmpId) -> Vec<&str> {
        let mut out = vec![self.get(id).name.as_str()];
        while let Some(m) = self.get(id).manager {
            out.push(&self.get(m).name);
            id = m;
        }
        out
    }

    fn headcount_under(&self, id: EmpId) -> usize {
        self.get(id).reports.iter().map(|r| 1 + self.headcount_under(*r)).sum()
    }
}

fn main() {
    let mut org = Org::default();
    let ceo = org.hire("Ada", None);
    let cto = org.hire("Grace", Some(ceo));
    let dev1 = org.hire("Linus", Some(cto));
    let _dev2 = org.hire("Barbara", Some(cto));
    let _cfo = org.hire("Ken", Some(ceo));

    println!("{:?}", org.chain_of_command(dev1));
    println!("under the CEO: {}", org.headcount_under(ceo));
    println!("under the CTO: {}", org.headcount_under(cto));
    // Trade-offs: no automatic freeing of removed nodes (use a free list or
    // generational indices, e.g. the `slotmap` crate), and a stale index is a
    // logic bug rather than a compile error. In exchange: no lifetimes, no
    // Rc, trivially serializable, fast.
}
