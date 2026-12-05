//! Day 8 · Receipt printer
//! Finish the bookshop receipt. Check your work with:  cargo test -p day008_receipt

use std::fmt;

/// One line on the receipt: what was bought, and the price for that line.
#[derive(Debug)]
struct Item {
    name: String,
    price: f64,
}

impl fmt::Display for Item {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // Warm-up · this doesn't compile. Read the help line and fix it.
        // 1 · Then line it up: name 16 wide on the left, price 8 wide on the right, 2 decimals.
        write!(f, "{} {}", self.name, self.price);
    }
}

fn main() {
    let book = Item {
        name: String::from("Rust book"),
        price: 39.99,
    };
    let pens = Item {
        name: String::from("3 x Pen"),
        price: 4.5,
    };
    let notebooks = Item {
        name: String::from("2 x Notebook"),
        price: 11.0,
    };

    // 2 · Before the items: the banner, 24 wide, centered, with = as the fill:
    //       ====== BOOK NOOK =======

    println!("{book}");
    println!("{pens}");
    println!("{notebooks}");

    // 3 · After the items: 24 dashes (a dash as the fill), then the total of the three prices,
    //     "Total" 16 wide on the left and the total 8 wide with 2 decimals:
    //       ------------------------
    //       Total              55.49

    // 4 · Last line, centered like the banner:
    //       ==== See you soon! =====

    // Challenge · print every item with {:?} to standard error, so the receipt stays clean.
}
