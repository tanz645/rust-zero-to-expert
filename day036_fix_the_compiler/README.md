# Day 36 · Fix the compiler: ten ownership puzzles

▶ Video: [Day 36 on YouTube](https://www.youtube.com/watch?v=AM1UeDMyMyQ) · 📗 Rust by Example: [Ownership and moves](https://doc.rust-lang.org/rust-by-example/scope/move.html)

Puzzles 1 to 5 are in the video. Puzzles 6 to 10 are here, and none of them compiles. Can you fix them all?
Each puzzle is a small program of its own in [`src/bin`](src/bin). The first comment tells you what it should print.

| Level | Puzzle | Command (run it from the repo folder) | What it's about |
|---|---|---|---|
| ● ○ ○ Warm-up | [`puzzle06.rs`](src/bin/puzzle06.rs) | `cargo run -p day036_fix_the_compiler --bin puzzle06` | A message, and a line in the wrong place. No clone |
| ● ● ○ Practice | [`puzzle07.rs`](src/bin/puzzle07.rs) | `cargo run -p day036_fix_the_compiler --bin puzzle07` | The cook and the bill both need the dish. One small clone |
| ● ● ○ Practice | [`puzzle08.rs`](src/bin/puzzle08.rs) | `cargo run -p day036_fix_the_compiler --bin puzzle08` | The loop takes the whole team. Clone only one name |
| ● ● ○ Practice | [`puzzle09.rs`](src/bin/puzzle09.rs) | `cargo run -p day036_fix_the_compiler --bin puzzle09` | A gift that you can give away only once. No clone |
| ● ● ● Challenge | [`puzzle10.rs`](src/bin/puzzle10.rs) | `cargo run -p day036_fix_the_compiler --bin puzzle10` | A small game with two players, and four errors. No clone |

Fix them one by one. When all five compile, run the tests. You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day036_fix_the_compiler
```

As long as one puzzle has an error, `cargo test` can't start. So use the commands in the table first.

## Three questions for every ownership error

1. **Which value?** It's in the first line: *borrow of moved value: `message`*.
2. **Where did it go?** Look for *value moved here*.
3. **Where do I still want it?** Look for *after move*.

## Your toolbox

| | Tool | When? |
|---|---|---|
| 1 | Use the new name | The value is still there, but it has a new owner |
| 2 | Change the order, or the place | You can use the value first, and give it away after that |
| 3 | Give it back from the function, and catch it | The function doesn't need to keep it |
| 4 | Clone | You really need two |

## If you get stuck

- **Puzzle 6:** after `let sent = message;` the message is gone. What if you print it one line earlier?
- **Puzzle 7:** *use of partially moved value: `order`* means that one part is missing. The cook only needs the dish. Which part do you clone?
- **Puzzle 8:** save the first name in its own variable **before** the loop. The compiler talks about borrowing here, with `&`. That comes tomorrow, on Day 37.
- **Puzzle 9:** Rust thinks that there's a day 3 after day 2, and maybe one more gift. How do you leave a loop? (Day 20)
- **Puzzle 10:** four errors look scary, but they're all the same one. `win` gives the player back, so catch it: `let ada = win(ada);`. And what about `show`?
- *no method named `clone` found for struct `Order`*: a struct of your own can't be cloned like that yet. Clone the text inside.

Solutions are published on the `solutions` branch 7 days after the video.

## 🏠 Module 5 homework

You've finished Module 5! The [ownership journal](../homework/m5_journal) has ten small programs, and you draw who owns what.
