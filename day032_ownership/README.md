# Day 32 · Ownership

▶ Video: [Day 32 on YouTube](https://www.youtube.com/watch?v=HJUk82wAg84) · 📘 The Book: [What is ownership?](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

Every value has one owner, like a locker with only one key. First you're the compiler for six small programs. Then you move some texts around yourself.
[`PUZZLES.md`](PUZZLES.md) has the six programs, and [`src/main.rs`](src/main.rs) is the place for your answers and your code. The tests in [`tests/ownership.rs`](tests/ownership.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day032_ownership` | It doesn't compile: somebody uses a name after the move |
| ● ● ○ Practice | | [`PUZZLES.md`](PUZZLES.md): which of the programs A to F compile? |
| ● ● ○ Practice | `cargo run -p day032_ownership` | `swapped`: swap two cups. `longest`: find the longest word |
| ● ● ● Challenge | `cargo test -p day032_ownership` | `shell_game`: three cups move around in a circle. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day032_ownership
```

When it's all done, `cargo run -p day032_ownership` prints this. The answers to the puzzles are hidden here, so you can find them yourself:

```text
greeting: Hello, Ferris!
puzzles A to C: […, …, …]
puzzles D to F: […, …, …]
swapped: coffee | tea
longest: teapot
game, 0 rounds: pearl | stone | shell
game, 1 round: shell | pearl | stone
game, 2 rounds: stone | shell | pearl
game, 100 rounds: shell | pearl | stone
```

## The three rules

1. Every value has an owner. The owner is a variable.
2. There's only one owner at a time. `let b = a;` moves a `String` from `a` to `b`, and `a` is empty after that.
3. When the owner goes away, the value goes away, too.

A number is different: `let b = a;` copies it, and you can use both. Day 33 explains why.

## If you get stuck

- *borrow of moved value* (E0382): read the three lines with the marks from top to bottom. "value moved here" is the place where the key goes away, and "value borrowed here after move" is the place where you still want to use the old name. The word "borrow" gets its own day (Day 37). Today, read it as "use".
- The compiler also says *consider cloning the value*. That works, too, but you don't need it today: `clone` is a part of Day 33.
- Not sure about a puzzle? Decide first, and then try the program on [play.rust-lang.org](https://play.rust-lang.org).
- *cannot assign twice to immutable variable* (E0384): a variable that gets a new text needs `mut`, or a new `let`.
- `swapped`: you can't swap two full cups directly. Put the first one on the table: `let table = left;`. Now `left` is empty, and there's room for the other one.
- `longest` says `kettle`: it has as many letters as `teapot`. Only move a word when it's really longer: `>`, not `>=`.
- `shell_game`: start at the end. `right` goes to the table first, then `middle` goes to `right`, and so on. In the loop, don't write `let` in front of `left`, `middle` and `right`: that makes new variables, and they're gone at the end of the round.

If you run `cargo clippy`, it may tell you about `std::mem::swap`. That's the short way to swap two values, and it needs `&mut` from Day 38. Today we do it by hand, so you can see the moves.

Solutions are published on the `solutions` branch 7 days after the video.
