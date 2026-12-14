# 🏠 Module 1 homework · Invoice generator

After [Day 8](../../day008_receipt), you can print a receipt where every column lines up. Now do it on your own, for a bigger job:
a freelancer's invoice with five items, a subtotal, 8% tax and a total, all with 2 decimals. Then check your work with a debug dump.

Everything you need is from Module 1 (Days 4 to 8): `println!` and `eprintln!`, widths, fill and alignment,
`{:?}` and `{:#?}`, and a `Display` for your own type.

[`src/main.rs`](src/main.rs) already has the `Item` type and the five items. It prints them, but not lined up.
The tests in [`tests/invoice.rs`](tests/invoice.rs) tell you when you're done.

## The spec

When it's done, `cargo run -p m1_invoice` prints this invoice on **standard output**:

```text
=========== INVOICE ============
Website design           1200.00
Logo                      350.00
Hosting (12 months)       119.88
Domain name                14.99
Support (3 hours)         225.00
--------------------------------
Subtotal                 1909.87
Tax 8%                    152.79
Total                    2062.66
========== Thank you! ==========
```

1. **The banner:** ` INVOICE `, centered in 32 characters, with `=` as the fill.
2. **The rows:** write them in `Display for Item`: the name 22 wide on the left, the price 10 wide on the right, with 2 decimals.
   Then `main` prints each item with `{}`.
3. **The dashes:** 32 of them. Print an empty value with `-` as the fill.
4. **Subtotal, tax and total:** add up the five prices, the tax is 8% of that (`* 0.08`), and the total is the two added together.
   Let Rust work them out: don't type the answers. Each line has its label 22 wide and its number 10 wide, like the rows.
5. **The goodbye line:** ` Thank you! `, centered like the banner.
6. **The debug dump:** print each item with `{:#?}` on **standard error** (`eprintln!`), in the same order.
   The invoice stays clean, and you still see what's inside each item:

```text
Item {
    name: "Website design",
    price: 1200.0,
}
```

**Try it:** `cargo run -p m1_invoice > invoice.txt`. The five `Item { … }` dumps stay on screen, and `invoice.txt` holds just the invoice.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m1_invoice` |
| ✅ Clean | No warnings, and clippy is happy | `cargo clippy -p m1_invoice -- -D warnings` |
| ✅ Tidy | Formatted the Rust way | `cargo fmt -p m1_invoice`, then `cargo fmt --check -p m1_invoice` |
| ✅ Documented | A `///` comment on `Item` and on its `Display`, saying what they're for | Read it back: would a stranger understand it? |

## If you get stuck

- *mismatched types*, *expected `Result<(), Error>`, found `()`*: there's a semicolon after `write!`. The last line of `fmt` has none (Day 8).
- *cannot multiply `f64` by `{integer}`*: write `0.08`, not `8`. A price is a float, and Rust never mixes the two.
- A row is too wide or too narrow: count the characters. 22 + 10 is 32, the same as the banner.
- The `Item { … }` dumps show up in `invoice.txt`: use `eprintln!`, not `println!`.

Solutions are published on the `solutions` branch 7 days after the Day 17 video.
