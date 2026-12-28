# Day 35 · Ownership and functions

▶ Video: [Day 35 on YouTube](https://www.youtube.com/watch?v=jzhFaIkINW8) · 📘 The Book: [Ownership and functions](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#ownership-and-functions)

When you give a `String` to a function, it's gone. If you still need it, the function has to give it back, and you have to catch it. Here you do that with names, a parcel and a card that everybody signs.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/give_back.rs`](tests/give_back.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day035_give_back` | It doesn't compile: `greet` keeps the name, but we still need it |
| ● ● ○ Practice | `cargo run -p day035_give_back` | `shout`, `measure` and `longer`: a text goes in, and something comes back |
| ● ● ○ Practice | | `unpack`: take only one part out of a parcel |
| ● ● ● Challenge | `cargo test -p day035_give_back` | `pass_around`: everybody signs the card, in a loop. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day035_give_back
```

When it's all done, `cargo run -p day035_give_back` prints:

```text
hello, Ada
bye, Ada
shout: hey!!
measure: strawberry 10
longer: banana
longer: apple
longer: plum
unpack: that was for Ada
unpack: a red scarf
card: Get well soon! A B C D
```

## What happens to my value?

| The first line of the function | After the call |
|---|---|
| `fn show(n: i32)` | You still have your number: it was copied |
| `fn show(text: String)` | Your text is gone |
| `fn show(text: String) -> String` | A text comes back. Catch it: `let a = show(a);` |

## If you get stuck

- *borrow of moved value* (E0382): the function took the value. Let it give the value back, or don't use it after the call.
- *consider changing this parameter type … to borrow instead*: that's the better way, and it comes on Day 37. Today, we give the value back.
- *cannot borrow `text` as mutable* (E0596): write `mut` in front of the parameter: `fn shout(mut text: String)`.
- *mismatched types* (E0308), with *expected `String`, found `()`*: the last line is what comes back. Write only the name there, without a semicolon.
- `measure`: `(text, text.len())` moves the text first, and then asks it for its length. Get the length one line earlier.
- *use of moved value: `card`* in the loop: every round gives the card away. Put it back into the same variable: `card = sign(card, letter);`. For that, `card` has to be `mut`.

Solutions are published on the `solutions` branch 7 days after the video.
