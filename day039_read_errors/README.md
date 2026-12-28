# Day 39 · Read borrow checker errors

▶ Video: [Day 39 on YouTube](https://www.youtube.com/watch?v=yhsLus1DBfI) · 📗 Rust by Example: [Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)

Here are five small programs, and the borrow checker says no to all of them. Read each error first, and fix it then. No clones!
Each program is in [`src/bin`](src/bin), and its first comment tells you what it should print.

| Level | Program | Command (run it from the repo folder) | What's in it |
|---|---|---|---|
| ● ○ ○ Warm-up | [`fix1.rs`](src/bin/fix1.rs) | `cargo run -p day039_read_errors --bin fix1` | A thermometer that shows an old number |
| ● ● ○ Practice | [`fix2.rs`](src/bin/fix2.rs) | `cargo run -p day039_read_errors --bin fix2` | A cake that's eaten before you look at the photo |
| ● ● ○ Practice | [`fix3.rs`](src/bin/fix3.rs) | `cargo run -p day039_read_errors --bin fix3` | A winner whose name is gone too early |
| ● ● ○ Practice | [`fix4.rs`](src/bin/fix4.rs) | `cargo run -p day039_read_errors --bin fix4` | A list with two boxes: you read one, and change the other |
| ● ● ● Challenge | [`fix5.rs`](src/bin/fix5.rs) | `cargo run -p day039_read_errors --bin fix5` | Two books, and three errors in one program |

Fix them one by one. When all five compile, run the tests. You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day039_read_errors
```

As long as one program has an error, `cargo test` can't start. So use the commands in the table first.

## Every borrow error is a story

Look for the lines with `----` and `^^^^`, and find these three places in your code:

1. 🤝 **The loan:** *borrow occurs here*, *is borrowed here*
2. 💥 **The problem:** what happens while the value is still lent
3. 👀 **The last use:** *borrow later used here*

The problem has to get out of the loan. Most of the time, you only have to move one line.

| Code | The story | Day |
|---|---|---|
| E0382 | You use it, but it's gone | 32 |
| E0499 | Two writers | 38 |
| E0502 | A reader and a writer | 38 |
| E0505 | You give it away while it's lent | 39 |
| E0506 | You change it while it's lent | 39 |
| E0597 | The owner goes too early | 39 |

Want to know more about one of them? Ask the compiler, it even works offline:

```bash
rustc --explain E0505
```

## If you get stuck

- **Number 1:** the display wants to show the number after it has changed. What if it shows it first?
- **Number 2:** you can't look at a photo of a cake that's gone. Look first, eat later.
- **Number 3:** look at the line with *dropped here while still borrowed*. Does the name really need its own block?
- **Number 4:** for Rust, `&list[0]` borrows the whole list. So finish with the first box before you change the second one.
- **Number 5:** three errors, three stories: E0506, E0597 and E0382. Fix one, run it again, and read the next one.

Solutions are published on the `solutions` branch 7 days after the video.
