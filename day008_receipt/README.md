# Day 8 · Build: a receipt printer

▶ Video: [Day 8 on YouTube](https://www.youtube.com/watch?v=7mQkwra95uY) · 📖 Rust by Example: [Formatted print](https://doc.rust-lang.org/rust-by-example/hello/print.html), [Display](https://doc.rust-lang.org/rust-by-example/hello/print/print_display.html) and [Formatting](https://doc.rust-lang.org/rust-by-example/hello/print/fmt.html)

The first project of the course: put Module 1 together. [`src/main.rs`](src/main.rs) has a bookshop `Item` type and three items.
Finish the receipt the way the video builds the cafe receipt: one row layout in `Display`, then a banner, dashes, a total and a goodbye line.
The tests in [`tests/receipt.rs`](tests/receipt.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day008_receipt` | It doesn't compile: one extra character in `Display`. Read the help line and fix it |
| ● ● ○ Practice | `cargo run -p day008_receipt` | Line up the rows in `Display`: the name 16 wide, the price 8 wide with 2 decimals |
| ● ● ○ Practice | | Add the banner before the items, then the dashes, the total and the goodbye line after them |
| ● ● ● Challenge | `cargo test -p day008_receipt` | Print every item with `{:?}` to standard error, so the receipt stays clean. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day008_receipt
```

When it's all done, `cargo run -p day008_receipt` prints the receipt on standard output and the check on standard error:

```text
====== BOOK NOOK =======
Rust book          39.99
3 x Pen             4.50
2 x Notebook       11.00
------------------------
Total              55.49
==== See you soon! =====
Item { name: "Rust book", price: 39.99 }
Item { name: "3 x Pen", price: 4.5 }
Item { name: "2 x Notebook", price: 11.0 }
```

**Bonus:** run `cargo run -p day008_receipt > receipt.txt`. The three `Item { … }` lines stay on screen, and `receipt.txt` holds just the receipt.

## The plan from the video

| Step | What you add | From |
|---|---|---|
| 1 · The banner | `println!("{:=^24}", " BOOK NOOK ");` | Day 6: fill and center |
| 2 · An `Item` type | `struct Item { name: String, price: f64 }` | Day 7: your own types |
| 3 · `Display` for `Item` | `write!(f, "{:<16}{:>8.2}", self.name, self.price)`, no semicolon | Day 7 |
| 4 · The items | `println!("{book}");` for every item | Day 5: inline slots |
| 5 · The total | `let total = book.price + pens.price + notebooks.price;` | Day 6: decimals |
| 6 · The check | `#[derive(Debug)]` and `eprintln!("{book:?}");` | Days 5 and 7 |

- `String::from("Rust book")` makes text the item owns. Strings get their own lessons in Phase 2.
- `use std::fmt;` at the top brings in `fmt`. Without it you get *E0433: cannot find module or crate `fmt`*: one error for every `fmt` you wrote. Skip the help line that says `cargo add fmt`.
- Display rounds `4.5` to `4.50` because the layout says `.2`. Debug shows the value as it's stored: `4.5`.

🏠 **Module 1 homework:** an invoice generator, on your own. See [`homework/m1_invoice`](../homework/m1_invoice).

Solutions are published on the `solutions` branch 7 days after the video.
