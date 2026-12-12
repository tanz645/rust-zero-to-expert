# Day 13 · Tuples

▶ Video: [Day 13 on YouTube](https://www.youtube.com/watch?v=F4XI1ngFCzI) · 📖 Rust by Example: [Tuples](https://doc.rust-lang.org/rust-by-example/primitives/tuples.html) · 📘 The Book: [The Tuple Type](https://doc.rust-lang.org/book/ch03-02-data-types.html#the-tuple-type)

Several values in one. [`src/main.rs`](src/main.rs) has a weather reading to read and take apart,
a score to keep, a `stats` function to finish and a grid to flip.
The tests in [`tests/tuples.rs`](tests/tuples.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day013_tuples` | It doesn't compile: *no field `3`*. Count from 0 and read the humidity |
| ● ● ○ Practice | `cargo run -p day013_tuples` | Take the reading apart with `let (temp, humidity, raining) = reading;`. Keep score with `score.0` and `score.1` |
| ● ● ○ Practice | | Finish `stats`: hand back the smallest, the biggest and the average, as one tuple |
| ● ● ● Challenge | `cargo test -p day013_tuples` | Flip the grid, so its rows become its columns. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day013_tuples
```

When it's all done, `cargo run -p day013_tuples` prints:

```text
humidity: 61 %
23.5 °C, 61 %, raining: true
home 2 : away 1
min 2, max 9, average 5
((1, 2), (3, 4))
((1, 3), (2, 4))
```

## Tuples in one table

| Code | Meaning |
|---|---|
| `let t = (23.5, 61, true);` | A tuple: a fixed number of values, of any types |
| `let t: (f64, i32, bool) = …;` | Its type: the types in parentheses, in order |
| `t.0`, `t.1`, `t.2` | Read one value. Count from 0 |
| `let mut t = …;` then `t.1 += 1;` | Change one value. The whole tuple has to be `mut` |
| `let (a, b, c) = t;` | Take it apart: each value gets its own name |
| `let (a, _, c) = t;` | `_` skips a value you don't need |
| `fn f() -> (i32, i32)` | A function that hands back two values at once |
| `grid.1.0` | Tuples inside tuples: chain the dots |
| `{t:?}` | Print a whole tuple, in parentheses |
| `(5,)` and `()` | A tuple with one value needs a comma. `()` is the empty tuple, called unit |

- *no field `3` on type …*: a tuple has a fixed length. The note lists the fields there are.
- *invalid format string: tuple index access isn't supported*: `{t.0}` doesn't work inside the braces. Write `{}` and put `t.0` after the comma, or take the tuple apart first.
- `a.min(b)` gives the smaller of two numbers, `a.max(b)` the bigger one.

Solutions are published on the `solutions` branch 7 days after the video.
