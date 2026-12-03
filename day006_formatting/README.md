# Day 6 · Formatting like a pro

▶ Video: [Day 6 on YouTube](https://www.youtube.com/watch?v=eNKRhjF0ZVw) · 📖 Rust by Example: [Formatting](https://doc.rust-lang.org/rust-by-example/hello/print/fmt.html)

[`src/main.rs`](src/main.rs) starts an order receipt. Finish it with **format specs**: widths, alignment, fills, decimals and number bases.
The tests in [`tests/formatting.rs`](tests/formatting.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day006_formatting` | It doesn't compile: the banner takes its width from the variable `width`, but something is missing. Read the error and fix the slot |
| ● ● ○ Practice | `cargo run -p day006_formatting` | Print `Day 006` with zero padding, then the order table, lined up with widths (not typed spaces) |
| ● ● ○ Practice | | A line of 24 dashes with a dash fill, the total with 2 decimals, then `42` in binary, octal and hex with prefixes |
| ● ● ● Challenge | `cargo test -p day006_formatting` | Print this course's orange, RGB (255, 122, 61), as the hex colour code `#FF7A3D`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day006_formatting
```

When it's all done, `cargo run -p day006_formatting` prints:

```text
======== ORDER =========
Day 006
Item         Qty   Price
Sticker        3    1.50
T-shirt        1   19.99
Ferris plush   2   12.00
------------------------
Total              48.49
42 = 0b101010 = 0o52 = 0x2a
#FF7A3D
```

## After the colon: how to print it

Everything after `:` inside the braces says *how* to print the value, in this order: `{value:[fill]align width .precision type}`.

| Spec | Meaning | Example | Prints |
|---|---|---|---|
| `{n:5}` | width: at least 5 characters | `{n:5}` with `n = 42` | `   42` |
| `<` `^` `>` | left, center, right | `{lang:^8}` with `lang = "Rust"` | `  Rust  ` |
| default side | text goes left, numbers go right | `{word:5}` with `word = "ab"` | `ab   ` |
| fill | any character before the arrow | `{title:=^21}` | `======= Day 6 =======` |
| `0` | zero padding, after the sign | `{day:03}` · `{temp:05}` with `-42` | `006` · `-0042` |
| `.N` | precision: decimals (rounded), or a maximum for text | `{price:.2}` · `{name:.3}` | `9.50` · `Fer` |
| `width$` | the width from a variable | `{lang:>width$}` with `width = 10` | `      Rust` |
| `b` `o` `x` `X` | binary, octal, hex, HEX (whole numbers only) | `{n:b}` · `{n:X}` | `101010` · `2A` |
| `#` | adds `0b` `0o` `0x` | `{n:#x}` · `{n:#010b}` | `0x2a` · `0b00101010` |

- Width is a **minimum**: a longer value is never cut. `{name:3}` still prints `Ferris`.
- A word at the end of the spec is read as a format type: `{lang:>width}` is the error *unknown format trait `width`*. Add `$`.
- `{price:x}` on a decimal number doesn't compile (`LowerHex` is not implemented for `{float}`): hex, octal and binary are for whole numbers.
- `{:-<24}` with an empty value `""` prints 24 dashes.

**Useful later:**
- `{:e}` prints scientific notation: `1234.5` → `1.2345e3`.
- `{:+}` always shows the sign: `+5`.
- `{:?}` and `{:#?}` print values for programmers. That's [Day 7](../day007_debug_display).

Solutions are published on the `solutions` branch 7 days after the video.
