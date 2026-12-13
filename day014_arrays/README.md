# Day 14 · Arrays & slices

▶ Video: [Day 14 on YouTube](https://www.youtube.com/watch?v=5EsSV9_8aeA) · 📖 Rust by Example: [Arrays and Slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html) · 📘 The Book: [The Array Type](https://doc.rust-lang.org/book/ch03-02-data-types.html#the-array-type)

A row of values of one type. [`src/main.rs`](src/main.rs) has a week of step counts: print one day, add them up,
find the best day, split the week into slices and flip it around.
The tests in [`tests/arrays.rs`](tests/arrays.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day014_arrays` | It doesn't compile: *this operation will panic at runtime*. Index 7 is out of bounds. Print Sunday, the last day |
| ● ● ○ Practice | `cargo run -p day014_arrays` | Add up the week with `iter` and `sum`, and find the best day with `iter` and `max` |
| ● ● ○ Practice | | Take the weekdays and the weekend as slices. Print the week latest day first, with `reverse` |
| ● ● ● Challenge | `cargo test -p day014_arrays` | Add up the weekdays and the weekend, each with `iter` and `sum` on its own slice. All 6 tests pass |

Tip: this out-of-bounds error shows up when the code is built, with `cargo run` or `cargo build`. `cargo check` doesn't report it.

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day014_arrays
```

When it's all done, `cargo run -p day014_arrays` prints:

```text
sunday: 5600
total: 53600, best: Some(12000)
weekdays: [4200, 8100, 6500, 9900, 7300]
weekend: [12000, 5600]
latest first: [5600, 12000, 7300, 9900, 6500, 8100, 4200]
week: 53600, weekdays: 36000, weekend: 17600
```

## Arrays and slices in one table

| Code | Meaning |
|---|---|
| `let xs: [i32; 5] = [72, 95, 88, 61, 79];` | An array: five `i32` values. The length is part of the type |
| `[0; 3]` | Three zeros: `[0, 0, 0]` |
| `xs.len()` | The length: 5 |
| `xs[0]`, `xs[4]` | The first and the last value. Indexes start at 0 |
| `xs[3] = 66;` | Change one value (the array needs `mut`) |
| `xs.get(9)` | `Some(value)` if the index is in range, `None` if it isn't |
| `&xs[1..4]` | A slice: indexes 1, 2 and 3 (up to 4, not including it). The `&` means *just look, don't copy*: it's a reference, with its own lesson on Day 37 |
| `&xs[..2]`, `&xs[3..]` | From the start, and to the end |
| `xs.iter().sum()` | Add them all up. Write the type of the answer: `let total: i32 = ...` |
| `xs.iter().max()` | The biggest, as an Option: `Some(95)`. Print it with `{:?}` |
| `xs.reverse();` | Flip the order in place (needs `mut`) |
| `part.iter().sum()` | The same tools work on a slice: this adds up just that part |

- *this operation will panic at runtime*: the compiler saw that the index is past the end. The last index is the length minus one.
- *index out of bounds: the len is 5 but the index is 5*: a **panic** at run time, when the compiler couldn't see the index first. Use `get` if the index might be too big.

Solutions are published on the `solutions` branch 7 days after the video.
