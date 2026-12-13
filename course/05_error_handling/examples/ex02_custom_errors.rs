//! Worked example 02: designing error types, by hand and with thiserror.
//!
//! Run it:   cargo run -p step05_error_handling --example ex02_custom_errors
//!
//! Scala: `sealed trait AppError extends Product with Serializable` + case
//! classes, and `leftMap` to convert. Rust: an enum + `From` impls, and `?`
//! does the conversion.

use std::fmt;
use std::num::ParseIntError;

// --- By hand ---------------------------------------------------------------

#[derive(Debug)]
enum OrderError {
    UnknownProduct(String),
    BadQuantity(ParseIntError),
    OutOfStock { product: String, wanted: u32, available: u32 },
}

// Display: the human-readable message.
impl fmt::Display for OrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OrderError::UnknownProduct(p) => write!(f, "unknown product {p:?}"),
            OrderError::BadQuantity(_) => write!(f, "quantity is not a number"),
            OrderError::OutOfStock { product, wanted, available } => {
                write!(f, "only {available} of {product} left, wanted {wanted}")
            }
        }
    }
}

// Error: marks it as an error type and exposes the underlying cause.
impl std::error::Error for OrderError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            OrderError::BadQuantity(e) => Some(e),
            _ => None,
        }
    }
}

// From: lets `?` convert a ParseIntError into an OrderError.
impl From<ParseIntError> for OrderError {
    fn from(e: ParseIntError) -> Self {
        OrderError::BadQuantity(e)
    }
}

fn order(product: &str, qty: &str) -> Result<u32, OrderError> {
    let stock = match product {
        "apple" => 5,
        "pear" => 0,
        _ => return Err(OrderError::UnknownProduct(product.to_string())),
    };
    let wanted: u32 = qty.parse()?; // From::from applied here
    if wanted > stock {
        return Err(OrderError::OutOfStock { product: product.into(), wanted, available: stock });
    }
    Ok(stock - wanted)
}

// --- With thiserror: identical behaviour, a fraction of the code --------------

#[derive(Debug, thiserror::Error)]
enum OrderError2 {
    #[error("unknown product {0:?}")]
    UnknownProduct(String),
    #[error("quantity is not a number")]
    BadQuantity(#[from] ParseIntError), // generates From + source()
    #[error("only {available} of {product} left, wanted {wanted}")]
    OutOfStock { product: String, wanted: u32, available: u32 },
}

fn main() {
    for (p, q) in [("apple", "2"), ("apple", "9"), ("kiwi", "1"), ("apple", "two")] {
        match order(p, q) {
            Ok(left) => println!("ok, {left} left"),
            Err(e) => {
                // Walk the error chain, like printing a Throwable's causes.
                print!("error: {e}");
                let mut source = std::error::Error::source(&e);
                while let Some(cause) = source {
                    print!(" (caused by: {cause})");
                    source = cause.source();
                }
                println!();
            }
        }
    }

    let e: OrderError2 = "x".parse::<u32>().unwrap_err().into();
    println!("thiserror version: {e} / {e:?}");
    let _ = (
        OrderError2::UnknownProduct(String::new()),
        OrderError2::OutOfStock { product: String::new(), wanted: 0, available: 0 },
    );
}
