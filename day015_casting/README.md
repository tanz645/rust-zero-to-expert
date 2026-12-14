# Day 15 · Casting, literals, inference & aliases

▶ Video: [Day 15 on YouTube](https://www.youtube.com/watch?v=Xn9pIgGQYFQ) · 📖 Rust by Example: [Types](https://doc.rust-lang.org/rust-by-example/types.html) · 📘 The Book: [Data Types](https://doc.rust-lang.org/book/ch03-02-data-types.html)

Turning one number type into another, on purpose. [`src/main.rs`](src/main.rs) has a ticket price to fix, three casts to predict,
an average to make exact, two types to name, and a secret code to make.
The tests in [`tests/casting.rs`](tests/casting.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day015_casting` | It doesn't compile: *cannot multiply `{integer}` by `{float}`*. Fix it with `as` |
| ● ● ○ Practice | `cargo run -p day015_casting` | Predict three casts and write your guesses in a tuple. Work out an exact average with `as f64` |
| ● ● ○ Practice | | Give two types a name with `type`: `Celsius` and `Seat` |
| ● ● ● Challenge | `cargo test -p day015_casting` | A secret code: a letter `as u8`, add 3, then `as char`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day015_casting
```

When it's all done, `cargo run -p day015_casting` prints:

```text
cost: 37.5
guesses: (9, 4, 254)
average: 7.5
today: 21.5 degrees, seat: (2, 3)
secret: R becomes U
```

## Casting, literals and aliases in one table

| Code | Meaning |
|---|---|
| `points as f64` | Turn a whole number into a float, so it can mix with floats |
| `9.99 as i32` | `9`: the part after the point is cut off. `as` never rounds |
| `9.99_f64.round() as i32` | `10`: round first, then cast |
| `big as u8` (`big` is an `i32` holding 300) | `44`: an integer that doesn't fit keeps only its last 8 bits |
| `300.0 as u8` | `255`: a float that doesn't fit stops at the edge |
| `'A' as u8`, `65u8 as char` | `65` and `'A'`: every char has a number |
| `255u8`, `2.5f32`, `1_000_000` | A type right after the number. Underscores are only for reading |
| `0xff`, `1e3` | Hex (255), and 1 times 10 to the power of 3 (a thousand, as an `f64`) |
| `let bonus = 30;` next to a `u8` | Inference: Rust works out the type from how the value is used |
| `type Meters = f64;` | A second name for a type. It isn't a new type: a `Meters` adds with any `f64` |
| `scores[pick as usize]` | Every index is a `usize`, and so is `scores.len()`. Cast an `i32` before you use it as an index |

- *cannot multiply `{integer}` by `{float}`*: Rust never mixes number types on its own. Cast one of them with `as`.
- *the type `[{integer}]` cannot be indexed by `i32`*: indexes are `usize`. Write `pick as usize`.
- *literal out of range for `u8`*: the number is too big for its type. A bare number right before `as` takes the type after `as`,
  so `260 as u8` is this error, and `-2 as u8` is *cannot apply unary operator `-`*. Write the type on the number: `260i32 as u8`.

Solutions are published on the `solutions` branch 7 days after the video.
