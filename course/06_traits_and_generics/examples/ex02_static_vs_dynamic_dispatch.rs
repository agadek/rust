//! Worked example 02: generics (static dispatch) vs trait objects (dynamic).
//!
//! Run it:   cargo run -p step06_traits_and_generics --example ex02_static_vs_dynamic_dispatch
//!
//! Generics are monomorphized: the compiler emits one copy of the function
//! per concrete type, like `@specialized` applied to everything. Calls are
//! direct and inlinable. A `dyn Trait` is a fat pointer (data + vtable),
//! like every JVM interface call. Use generics by default and `dyn` when you
//! need a heterogeneous collection or want to cut compile time/binary size.

trait Notifier {
    fn notify(&self, msg: &str) -> String;
}

struct Email {
    to: String,
}
struct Sms {
    number: String,
}

impl Notifier for Email {
    fn notify(&self, msg: &str) -> String {
        format!("email to {}: {msg}", self.to)
    }
}
impl Notifier for Sms {
    fn notify(&self, msg: &str) -> String {
        format!("sms to {}: {msg}", self.number)
    }
}

// Static: one version for Email, one for Sms, chosen at compile time.
fn send_static<N: Notifier>(n: &N, msg: &str) -> String {
    n.notify(msg)
}

// Dynamic: one version; the method is looked up in the vtable at runtime.
fn send_dynamic(n: &dyn Notifier, msg: &str) -> String {
    n.notify(msg)
}

// `impl Trait` in return position: "some concrete type I won't name".
// Static dispatch; the function must return a single concrete type.
fn default_notifier() -> impl Notifier {
    Email { to: "ops@example.com".into() }
}

// To return *different* types from one function you need `Box<dyn Trait>`.
fn notifier_for(kind: &str) -> Box<dyn Notifier> {
    match kind {
        "sms" => Box::new(Sms { number: "+48 600 000 000".into() }),
        _ => Box::new(Email { to: "someone@example.com".into() }),
    }
}

// Generic struct: holds a statically-known notifier.
struct Alerting<N: Notifier> {
    notifier: N,
}
impl<N: Notifier> Alerting<N> {
    fn alert(&self, what: &str) -> String {
        self.notifier.notify(&format!("ALERT {what}"))
    }
}

fn main() {
    let e = Email { to: "a@b.c".into() };
    let s = Sms { number: "123".into() };
    println!("{}", send_static(&e, "hi"));
    println!("{}", send_dynamic(&s, "hi"));
    println!("{}", default_notifier().notify("from impl Trait"));

    // Heterogeneous collection: only possible with trait objects.
    let all: Vec<Box<dyn Notifier>> = vec![Box::new(e), Box::new(s), notifier_for("sms")];
    for n in &all {
        println!("{}", n.notify("broadcast"));
    }

    // Here N = Box<dyn Notifier>. A Box<dyn Notifier> does not implement
    // Notifier automatically; it works only because of the forwarding impl at
    // the bottom of this file. Comment that impl out to see the error.
    let a = Alerting { notifier: notifier_for("email") };
    println!("{}", a.alert("disk full"));

    println!(
        "size of &Email: {} bytes, &dyn Notifier: {} bytes",
        std::mem::size_of::<&Email>(),
        std::mem::size_of::<&dyn Notifier>()
    );
}

// Forwarding impl so a Box<dyn Notifier> can be used where `N: Notifier`.
impl Notifier for Box<dyn Notifier> {
    fn notify(&self, msg: &str) -> String {
        (**self).notify(msg)
    }
}
