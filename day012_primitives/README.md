# Day 12 · Floats, bool & char

▶ Video: [Day 12 on YouTube](https://www.youtube.com/watch?v=p8_dNa5K8zI) · 📖 Rust by Example: [Literals and operators](https://doc.rust-lang.org/rust-by-example/primitives/literals.html) · 📘 The Book: [Floating-Point Types](https://doc.rust-lang.org/book/ch03-02-data-types.html#floating-point-types)

Decimals, true or false, and single characters. [`src/main.rs`](src/main.rs) has a temperature to convert,
a picnic to plan, a grade to store and some file permissions made of bits.
The tests in [`tests/primitives.rs`](tests/primitives.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day012_primitives` | It doesn't compile: *cannot multiply `{integer}` by `{float}`*. Make `celsius` a float |
| ● ● ○ Practice | `cargo run -p day012_primitives` | Convert 98.6 °F to Celsius, and print it with one digit after the point: `{body_c:.1}` |
| ● ● ○ Practice | | Is it picnic weather? Work it out with `>`, `&&` and `!`. Then make the grade a `char` and check if it's `'A'` |
| ● ● ● Challenge | `cargo test -p day012_primitives` | File permissions as bits: join `read` and `run` with `\|`, then test for `run` with `&`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day012_primitives
```

When it's all done, `cargo run -p day012_primitives` prints:

```text
20 °C = 68 °F
98.6 °F = 37.0 °C
23.5 °C, raining: false, picnic: true
grade: A, top grade: true
read 100, write 010, run 001
perms: 101, can run: true
```

## Floats, bool and char in one table

| Code | Meaning |
|---|---|
| `let x = 2.5;` | A float. With no type written, it's an `f64` |
| `let y: f32 = 2.5;` | A smaller float: 32 bits, about 7 digits |
| `7 / 2` and `7.0 / 2.0` | `3` and `3.5`. Integer division drops the part after the point |
| `7 % 2` | `1`, the remainder |
| `{x:.2}` | Print a float with 2 digits after the point |
| `true`, `false` | The two `bool` values |
| `&&`, `\|\|`, `!` | And, or, not |
| `'R'`, `'🦀'` | A `char`: one character in single quotes. Always 4 bytes |
| `"R"` | Double quotes make a string, not a char |
| `0b101` | A number written in bits |
| `{x:03b}` | Print it in bits, padded to 3 digits |
| `a \| b`, `a & b` | Bit or (join bits), bit and (keep the bits both have) |

- *cannot multiply `{integer}` by `{float}`*: Rust never mixes an integer and a float for you. Write both as floats, like `20.0`.
- `0.1 + 0.2` prints `0.30000000000000004`. Most decimals have no exact float, so Rust keeps the closest one. Round when you print, with `{:.2}`.

Solutions are published on the `solutions` branch 7 days after the video.
