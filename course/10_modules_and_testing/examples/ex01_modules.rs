//! Worked example 01: modules, paths and visibility, all in one file.
//!
//! Run it:   cargo run -p step10_modules_and_testing --example ex01_modules
//!
//! | Scala                         | Rust                                     |
//! |-------------------------------|------------------------------------------|
//! | `package a.b`                 | `mod a { mod b { .. } }` or files `a/b.rs` |
//! | public by default             | **private** by default                   |
//! | `private[pkg]`                | `pub(crate)`, `pub(super)`, `pub(in path)` |
//! | `import a.b.{C, D}`           | `use a::b::{C, D};`                      |
//! | `import a.b._`                | `use a::b::*;` (discouraged outside preludes) |
//! | `import a.b.{C => E}`         | `use a::b::C as E;`                      |
//! | package object exports        | `pub use` re-exports                     |
//!
//! In a real crate, `mod shop;` in lib.rs loads `src/shop.rs` (or
//! `src/shop/mod.rs`), and `mod cart;` inside that loads `src/shop/cart.rs`.
//! The module tree is declared explicitly; files are not discovered.

mod shop {
    // A private item: visible inside `shop` and its descendants only.
    const TAX_PERCENT: u64 = 23;

    pub mod catalog {
        #[derive(Debug, Clone)]
        pub struct Product {
            pub name: String, // public field
            price_cents: u64, // private field: construct via `new`
        }

        impl Product {
            pub fn new(name: &str, price_cents: u64) -> Self {
                Product { name: name.into(), price_cents }
            }
            pub fn price_cents(&self) -> u64 {
                self.price_cents
            }
        }
    }

    pub mod cart {
        // `super::` = parent module, like `..` in a path.
        use super::TAX_PERCENT;
        use super::catalog::Product; // children can see their ancestors' private items

        #[derive(Debug, Default)]
        pub struct Cart {
            items: Vec<Product>,
        }

        impl Cart {
            pub fn add(&mut self, p: Product) {
                self.items.push(p);
            }
            pub fn total_with_tax(&self) -> u64 {
                let net: u64 = self.items.iter().map(Product::price_cents).sum();
                net + net * TAX_PERCENT / 100
            }
            // Visible in the whole crate, not to users of the library.
            pub(crate) fn len(&self) -> usize {
                self.items.len()
            }
        }
    }

    // Re-export: users write `shop::Cart` instead of `shop::cart::Cart`.
    pub use cart::Cart;
    pub use catalog::Product;
}

// `crate::` is an absolute path from the crate root.
use crate::shop::{Cart, Product};

fn main() {
    let mut cart = Cart::default();
    cart.add(Product::new("book", 4000));
    cart.add(Product::new("pen", 500));
    println!("{} items, total {} cents", cart.len(), cart.total_with_tax());

    // let p = shop::catalog::Product { name: "x".into(), price_cents: 1 };
    // ERROR E0451: field `price_cents` is private
    // println!("{}", shop::TAX_PERCENT);
    // ERROR E0603: constant `TAX_PERCENT` is private
}
