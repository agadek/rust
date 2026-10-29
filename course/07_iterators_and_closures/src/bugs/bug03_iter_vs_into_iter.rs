//! Bug 03: error[E0507]: cannot move out of `p.name` which is behind a shared
//! reference.
//!
//! `iter()` yields `&Person`. Taking `p.name` would move the String out of
//! a value you only borrow. Either you need the people afterwards (then
//! clone or borrow the names as `&str`), or you don't (then consume the
//! vector with `into_iter()` and move the names out, for free).

pub struct Person {
    pub name: String,
    pub age: u32,
}

/// Names of adults. The caller hands over `people` and doesn't need it back.
pub fn adult_names(people: Vec<Person>) -> Vec<String> {
    people.into_iter().filter(|p| p.age >= 18).map(|p| p.name).collect()
}

#[test]
fn adults() {
    let people = vec![Person { name: "Ada".into(), age: 36 }, Person { name: "Tim".into(), age: 12 }];
    assert_eq!(adult_names(people), vec!["Ada"]);
}
