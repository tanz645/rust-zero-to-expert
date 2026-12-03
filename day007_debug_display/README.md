# Day 7 · Debug vs Display

▶ Video: [Day 7 on YouTube](https://www.youtube.com/watch?v=l5vXUtH5k8g) · 📖 Rust by Example: [Debug](https://doc.rust-lang.org/rust-by-example/hello/print/print_debug.html), [Display](https://doc.rust-lang.org/rust-by-example/hello/print/print_display.html) and [Testcase: List](https://doc.rust-lang.org/rust-by-example/hello/print/print_display/testcase_list.html)

[`src/main.rs`](src/main.rs) has three types of its own: a `Point`, a `Temperature` and a `List`. Print them for programmers with **Debug**, and for users with **Display**.
The tests in [`tests/debug_display.rs`](tests/debug_display.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day007_debug_display` | It doesn't compile: the point can't print with `{:?}` yet. Read the help line and fix it |
| ● ● ○ Practice | `cargo run -p day007_debug_display` | Pretty print the point, then write `Display` for it, so it prints `(3, -2)` |
| ● ● ○ Practice | | Print the temperature both ways: Debug shows every digit, Display shows one decimal, like `21.5°C` |
| ● ● ● Challenge | `cargo test -p day007_debug_display` | Change `Display` for `List`, so it prints `[0: 9, 1: 7, 2: 10]`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day007_debug_display
```

When it's all done, `cargo run -p day007_debug_display` prints:

```text
x is 3, y is -2
celsius is 21.456
Point { x: 3, y: -2 }
Point {
    x: 3,
    y: -2,
}
(3, -2)
Temperature { celsius: 21.456 }
21.5°C
[0: 9, 1: 7, 2: 10]
```

## "Warning: fields are never read"

You get this warning when the only thing that looks at your fields is `#[derive(Debug)]`. Try it: keep one `println!("{home:?}");` and delete the lines that use `home.x` and `home.y`.

- It's a **warning**, not an error. The program still runs.
- Rust ignores Debug here on purpose, because Debug output is only for you. The note says so: *"`Point` has a derived impl for the trait `Debug`, but this is intentionally ignored during dead code analysis"*.
- **The fix:** use the fields. `home.x` in `main` counts, and so does `self.x` inside `Display`. The starter already has two lines that use them, so you won't see the warning here.

## Two lenses

| | Display | Debug |
|---|---|---|
| Format | `{}` | `{:?}`, or `{:#?}` for pretty print |
| Who reads it | your users | you, the programmer |
| `"Ferris "` prints | `Ferris ` (the space is hard to see) | `"Ferris "` |
| `"Hello\nRust"` prints | two lines | `"Hello\nRust"` |
| A list like `[9, 7, 10]` | doesn't compile | `[9, 7, 10]` |
| Your own struct | you write it: `impl fmt::Display for …` | Rust writes it: `#[derive(Debug)]` |

## The Display template

Change only the name of the type and the `write!` line:

```rust
use std::fmt;

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}
```

- `self` is the value being printed, and `f` is where the text goes.
- `write!` works like `println!`, but it writes into `f` and adds no new line.
- The last `write!` has **no semicolon**: the function hands its result back. With a `;` you get `E0308: mismatched types`.
- With several writes, every one except the last ends in `?;`, which means "if this write fails, stop here".
- `E0277` with *doesn't implement `Debug`* or *doesn't implement `std::fmt::Display`* means that lens is missing for that type.

**Useful later:**
- `dbg!(value)` prints the file, the line and the value to standard error. Good for hunting a bug.
- `#[derive(Debug)]` works when every field has Debug too.
- A width like `{home:>12}` is ignored by a plain `write!`. `f.pad("text")` respects it.

Solutions are published on the `solutions` branch 7 days after the video.
