# Day 42 · A text analyzer

▶ Video: [Day 42 on YouTube](https://www.youtube.com/watch?v=ub7_HNiPoys) · 📕 Rust documentation: [All methods of `str`](https://doc.rust-lang.org/std/primitive.str.html)

You build small functions that read a text: the shortest word, the long words, a word turned around, and a whole sentence that you can read backwards.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/text_analyzer.rs`](tests/text_analyzer.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day042_text_analyzer` | It doesn't compile: `shout` makes a new text, but its arrow says something else |
| ● ● ○ Practice | `cargo run -p day042_text_analyzer` | `shortest_word`: like `longest_word` from the video, the other way round |
| ● ● ○ Practice | | `count_longer` and `turn_around`: count the long words, and turn a word around |
| ● ● ● Challenge | `cargo test -p day042_text_analyzer` | `reads_backwards`: a whole sentence. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day042_text_analyzer
```

When it's all done, `cargo run -p day042_text_analyzer` prints:

```text
shout: HELLO
shortest: big
shortest: Go
longer than 3: 1
longer than 4: 2
backwards: barc
backwards: desserts
sentence 1: true
sentence 2: false
sentence 3: true
```

## New text or window?

| What you need | Give back | Why? |
|---|---|---|
| A word from the text | `&str` | It's already there, so a window is enough |
| A word without its marks | `&str` | A smaller window |
| All letters big or small | `String` | The letters change |
| The letters in a new order | `String` | This text doesn't exist yet |

## If you get stuck

- *mismatched types* (E0308), with *expected `&str`, found `String`*: the function makes a new text. Then its arrow has to say `String`. An `&` in front doesn't help: that's E0515, because the new text goes away at the end of the function.
- `shortest_word`: if you start with an empty text, no word is shorter. So start with the whole text.
- `count_longer`: `red.` has 4 letters, if you count the dot. Use `clean` first.
- `turn_around`: start with `String::new()`, and `push` every letter from `word.chars().rev()`.
- `reads_backwards`: first make a new text with only the letters, all of them small. Then turn that text around with `turn_around`, and compare.

This was the last day of Module 6. Do you want more? The [module homework](../homework/m6_string_utils) is waiting for you.

Solutions are published on the `solutions` branch 7 days after the video.
