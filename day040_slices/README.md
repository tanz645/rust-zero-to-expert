# Day 40 · Slices

▶ Video: [Day 40 on YouTube](https://www.youtube.com/watch?v=0aovm30F_RI) · 📗 Rust by Example: [Arrays and slices](https://doc.rust-lang.org/rust-by-example/primitives/array.html) · 📘 The Rust Book: [The slice type](https://doc.rust-lang.org/book/ch04-03-slices.html)

A slice is a window: you borrow only a part of a text, or a part of a list, and nothing is copied. Here you cut the ending off a file name, take half of a list, find the biggest number, and find the last word of a text.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/slices.rs`](tests/slices.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day040_slices` | It doesn't compile: `greet` is too strict about its texts |
| ● ● ○ Practice | `cargo run -p day040_slices` | `without_ending`: `photo.png` becomes `photo` |
| ● ● ○ Practice | | `first_half` and `biggest`: half of a list, and the biggest number in a slice |
| ● ● ● Challenge | `cargo test -p day040_slices` | `last_word`: find it from the end. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day040_slices
```

When it's all done, `cargo run -p day040_slices` prints:

```text
hi, Ada Lovelace!
hi, Ada!
hi, Bob!
file: photo
file: cat
file: notes
first half: [12, 45, 7]
first half: [1, 2]
best of all: 88
best of the first half: 45
warmest day: -3
last word: Rust
last word: crab
```

## Which part do you get?

| You write | You get |
|---|---|
| `&text[0..5]` | From place 0, and stop just before 5 |
| `&text[..5]` | The same: without a first number, it starts at 0 |
| `&text[6..]` | From place 6 to the end |
| `&text[..]` | Everything |

It's the same for a list of numbers, like `&scores[..2]`.

## If you get stuck

- *mismatched types* (E0308), with *expected `&String`, found `&str`*: a part of a text is a `&str`, and so is a text in quotes. Which type does `greet` need?
- `without_ending`: `file.find('.')` gives you `Some` with the place of the dot, or `None`. Use a `match`, like `first_word` in the video.
- *mismatched types* (E0308), with *expected `&str`, found `str`*: you forgot the `&` in front of the part.
- `first_half`: `numbers.len()` is the length, so half of it is `numbers.len() / 2`.
- `biggest`: don't start with 0. If all numbers are below zero, 0 would win. Start with the first number of the slice. And in a loop over a slice, `n` is a reference, so write `*n` (Day 38).
- `last_word`: if the space is at place 10, the word starts at 11.
- *range end index 5 out of range* or *is not a char boundary*: the program stops, because there's no such place. Don't guess the numbers, ask `find` or `len`.

Solutions are published on the `solutions` branch 7 days after the video.
