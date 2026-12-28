# Day 41 · The word ref

▶ Video: [Day 41 on YouTube](https://www.youtube.com/watch?v=JaDzb1cQ7D4) · 📗 Rust by Example: [The ref pattern](https://doc.rust-lang.org/rust-by-example/scope/borrow/ref.html)

A pattern can take a value out of its box, or only borrow it. Here you read a letter without taking it, make a word louder inside its box, celebrate a birthday, and help a whole team.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/ref_pattern.rs`](tests/ref_pattern.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day041_ref_pattern` | It doesn't compile: we only want to read the letter, but the `match` takes it |
| ● ● ○ Practice | `cargo run -p day041_ref_pattern` | `count_big`: put an `&` into the pattern, so you don't need the star |
| ● ● ○ Practice | | `louder` and `birthday`: change something that's inside |
| ● ● ● Challenge | `cargo test -p day041_ref_pattern` | `help_the_team`: one loop and one pattern. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day041_ref_pattern
```

When it's all done, `cargo run -p day041_ref_pattern` prints:

```text
letter: see you at 8
still there: Some("see you at 8")
big numbers: 3
louder: Some("hey!")
happy birthday, Bob! You're 30 now.
person: ("Bob", 30)
Ada has 12
Bob has 10
Cleo has 10
team: [("Ada", 12), ("Bob", 10), ("Cleo", 10)]
```

## What does the pattern do?

| You write | What happens |
|---|---|
| `match gift { Some(text) => …` | The text is taken out of the box |
| `match gift { Some(ref text) => …` | The text stays, and you borrow it |
| `match &gift { Some(text) => …` | The same: a borrowed box, so everything inside is borrowed, too |
| `match gift { Some(ref mut text) => …` | You borrow it, and you may change it |
| `for &score in &scores` | The opposite: the `&` takes the reference off |

## If you get stuck

- *borrow of partially moved value* (E0382): a part of the value was taken out. The help line shows where `ref` goes. Or write `&` in front of the value.
- `count_big`: `numbers` is a slice, so every `n` is a reference. With `for &n in numbers`, it's a normal number. Then the star has to go, too.
- *cannot borrow … as mutable, as it is not declared as mutable* (E0596): if you want to change what's inside, the box has to be `mut`.
- `birthday`: you only read the name, so it's `ref name`. You change the age, so it's `ref mut age`. Both go into one `let`.
- `help_the_team`: loop over `&mut team`, with `(name, points)` as the pattern. Then `points` is a reference, so write `*points`.

Solutions are published on the `solutions` branch 7 days after the video.
