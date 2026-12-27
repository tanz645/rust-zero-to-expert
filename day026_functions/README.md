# Day 26 · Functions

▶ Video: [Day 26 on YouTube](https://www.youtube.com/watch?v=0lvYVqtv4Pg) · 📖 Rust by Example: [Functions](https://doc.rust-lang.org/rust-by-example/fn.html) · 📘 The Book: [Functions](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html)

A function is a machine: you put something in, and something comes out.
Its first line, the signature, is the label: the name, what goes in, and after the `->` what comes out.
[`src/main.rs`](src/main.rs) has one function with a mistake, and room for four of your own.
The tests in [`tests/functions.rs`](tests/functions.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day026_functions` | It doesn't compile: *mismatched types*. Fix the first line of `coffee` |
| ● ● ○ Practice | `cargo run -p day026_functions` | Write `is_even`. It gives back a `bool` |
| ● ● ○ Practice | | Write `c_to_f`, from Celsius to Fahrenheit, with `f64` |
| ● ● ○ Practice | | Write `max3`, the biggest of three numbers |
| ● ● ● Challenge | `cargo test -p day026_functions` | Write `fine` for late library books. Leave early with `return`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day026_functions
```

When it's all done, `cargo run -p day026_functions` prints:

```text
4 cups: 12
is 1 even? false
is 2 even? true
is 3 even? false
is 4 even? true
0 C = 32 F
20 C = 68 F
100 C = 212 F
3, 9, 5: 9
8, 2, 4: 8
1, 6, 7: 7
-5 days late: 0
0 days late: 0
5 days late: 10
10 days late: 20
15 days late: 20
```

## A function, part by part

```rust
fn food(pizzas: i32, drinks: i32) -> i32 {
    pizzas * 9 + drinks * 3
}
```

| Part | What it says |
|---|---|
| `fn food` | The name. Call it with `food(2, 1)` |
| `(pizzas: i32, drinks: i32)` | The parameters: what goes in. Each one has a name and a type |
| `-> i32` | The type that comes back. No arrow means that nothing comes back |
| `pizzas * 9 + drinks * 3` | The last line has no semicolon, so it's the answer |

`return 0;` leaves the function right there, with 0 as the answer. On the last line, you don't need `return`.

## If you get stuck

- *mismatched types … expected `()`* with *help: try adding a return type* (E0308): the first line needs an arrow and a type.
- *mismatched types … remove this semicolon to return this value* (E0308): the last line of the function has a semicolon.
- *expected `()`, found integer* inside an `if` (E0308): a value in the middle of a function isn't the answer. Leave with `return 0;`.
- *this function takes 3 arguments but 2 arguments were supplied* (E0061): one number is missing in the call.
- *cannot multiply `f64` by `{integer}`* (E0277): with `f64`, write `9.0`, `5.0` and `32.0`.
- *expected one of `:`, `@`, or `|`*: a parameter needs a type, like `n: i32`.
- *cannot find function `is_even` in this scope* (E0425): check the name, and write the function above or below `main`.

Solutions are published on the `solutions` branch 7 days after the video.
