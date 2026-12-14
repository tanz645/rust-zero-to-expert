//! Module 1 homework · Invoice generator
//! Read README.md for the spec. Check your work with:  cargo test -p m1_invoice

use std::fmt;

/// One line on the invoice: what was sold, and its price.
#[derive(Debug)]
struct Item {
    name: String,
    price: f64,
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Line it up: see the README.
        write!(f, "{} {}", self.name, self.price)
    }
}

fn main() {
    let design = Item {
        name: String::from("Website design"),
        price: 1200.0,
    };
    let logo = Item {
        name: String::from("Logo"),
        price: 350.0,
    };
    let hosting = Item {
        name: String::from("Hosting (12 months)"),
        price: 119.88,
    };
    let domain = Item {
        name: String::from("Domain name"),
        price: 14.99,
    };
    let support = Item {
        name: String::from("Support (3 hours)"),
        price: 225.0,
    };

    // Print the whole invoice here: see the README for every line.
    println!("{design}");
    println!("{logo}");
    println!("{hosting}");
    println!("{domain}");
    println!("{support}");
}
