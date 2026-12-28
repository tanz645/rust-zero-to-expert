# 🏠 Module 6 homework · Text tools without a clone

Real programs work with text all day long: names, titles, search words. In this homework you build five small text tools. And there's one rule: **no clone**. Every function only borrows its text, and it makes a new `String` only if the letters really change.

Everything you need is from Module 6 (Days 37 to 42). Take about 45 minutes.

## The task

Open [`src/main.rs`](src/main.rs), and write the five functions. `main` is already finished.

| | Function | Example | Gives back |
|---|---|---|---|
| 1 | `capitalize` | `ferris` → `Ferris` | a new `String` |
| 2 | `title` | `the little crab` → `The Little Crab` | a new `String` |
| 3 | `reverse_words` | `one two three` → `three two one` | a new `String` |
| 4 | `is_palindrome` | `level` → `true` | a `bool` |
| 5 | `longest_palindrome` | `bananas` → `anana` | a window: `&str` |

The rules:

- No `.clone()`, `.to_string()`, `.to_owned()` or `String::from(…)`. You start a new text with `String::new()`, or with a method that changes letters, like `to_uppercase()`.
- `longest_palindrome` gives back a part of the text that it got. Nothing is copied.
- All texts here use simple English letters, so one letter is one byte.

Check your work from the repo folder:

```bash
cargo test -p m6_string_utils
```

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m6_string_utils` |
| ✅ Borrowed | There's no clone anywhere, and number 5 gives back a `&str` | the test `without_a_clone` |
| ✅ Clean | Clippy has nothing to say | `cargo clippy -p m6_string_utils` |
| ✅ Explained | You can say why 1, 2 and 3 need a new `String`, and why 5 doesn't | Tell a friend, or a rubber duck 🦆 |

## If you get stuck

- **`capitalize`**: cut the word into two windows, like on Day 40: `word[..1]` and `&word[1..]`. The first one gets big with `to_uppercase()`, and that's already a new `String`. Then add the rest with `push_str`.
- *start byte index 1 is out of bounds*, or *end byte index 1 is out of bounds*: the word is empty, so it has no first letter. Check `word.is_empty()` first, and leave early.
- **`title`**: you already have `capitalize`, so use it. The question is only where the spaces go. Is your result still empty? Then this is the first word, and it needs no space.
- **`reverse_words`**: `split_whitespace().rev()` starts with the last word.
- **`longest_palindrome`**: try every window. One loop picks the start, and a loop inside picks the end. `&text[start..end]` is the window. With `start..end`, the end isn't in the window, so it has to go up to `text.len()`.
- Do you get a longer answer than `anana`? Then look at `is_palindrome` first.

Want more? How many windows does your program try for a text with 100 letters? Count them in the loop. In Phase 3, we talk about faster ways.

Solutions are published on the `solutions` branch 7 days after the Day 42 video.
