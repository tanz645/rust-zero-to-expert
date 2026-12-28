# Day 34 · Drop: who cleans up, and when?

▶ Video: [Day 34 on YouTube](https://www.youtube.com/watch?v=t1eaDDSWnhg) · 📘 Rust by Example: [RAII](https://doc.rust-lang.org/rust-by-example/scope/raii.html)

At the closing brace, Rust cleans up for you. Here you make that visible: guests say goodbye when they leave, and lights turn off when they go away.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/guests.rs`](tests/guests.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day034_drop` | It doesn't compile: somebody talks to a guest who has already left |
| ● ● ○ Practice | | `who_leaves_when`: four guests. Write down the order they leave in |
| ● ● ○ Practice | `cargo run -p day034_drop` | `lunch`: Bob leaves at the end of a block. `party`: three guests leave in the order they came |
| ● ● ● Challenge | `cargo test -p day034_drop` | Write `impl Drop for Light`, and plan the `evening`. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day034_drop
```

When it's all done, `cargo run -p day034_drop` prints this. The order in `who_leaves_when` is hidden, so you can find it yourself:

```text
hello, Ada
bye, Ada
order: ['…', '…', '…', '…']
lunch: Bob eats soup
bye, Bob
lunch: the table is free
party: Eva, Finn and Gina
bye, Eva
bye, Finn
bye, Gina
light on: kitchen
light on: bath
light off: bath
light on: bedroom
light off: bedroom
light off: kitchen
```

## Three ways to leave

| When | You write |
|---|---|
| At the end of the function | nothing: it happens at the closing brace |
| At the end of a block | `{` … `}` around the lines that need the value |
| Right now | `drop(ada);` |

If more than one value goes at the same closing brace, the newest one goes first: last in, first out.

## If you get stuck

- *borrow of moved value: `ada`* (E0382): `drop(ada)` takes the value away. Everything you want to do with Ada has to come before it.
- `lunch`: `let bob = …` has to be in the block, too. If only the `println!` is in it, Bob stays until the end of the function.
- *cannot find value `bob` in this scope*: after the closing brace of the block, Bob is gone. Only the lines about Bob belong in the block.
- *explicit use of destructor method* (E0040): you wrote `eva.drop()`. Write `drop(eva)`.
- `impl Drop for Light`: it's the same as the one for `Guest`, with another type and another text. `&mut self` is explained on Day 38. Today, just copy it.
- `evening`: the kitchen light doesn't need any extra line. Only the bath light has to go off early.

Solutions are published on the `solutions` branch 7 days after the video.
