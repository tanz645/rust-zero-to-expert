# Day 31 · Stack and heap

▶ Video: [Day 31 on YouTube](https://www.youtube.com/watch?v=TacXaQcICZM) · 📘 The Book: [The stack and the heap](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

Where do your values live? First draw the memory of four small programs on paper. Then watch a `String` get bigger shelves.
[`WORKSHEET.md`](WORKSHEET.md) has the four programs, and [`src/main.rs`](src/main.rs) is the place for your numbers and your code. The tests in [`tests/memory.rs`](tests/memory.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day031_stack_heap` | It doesn't compile: a text wants to grow, but it isn't allowed to |
| ● ● ○ Practice | | [`WORKSHEET.md`](WORKSHEET.md): draw the memory of snippets A to D, and count the bytes |
| ● ● ○ Practice | `cargo run -p day031_stack_heap` | `stars`: build a `String` with `n` stars, one `push` at a time |
| ● ● ● Challenge | `cargo test -p day031_stack_heap` | `new_shelves`: how many times does a `String` need a bigger shelf? All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day031_stack_heap
```

When it's all done, `cargo run -p day031_stack_heap` prints this. The numbers for the worksheet are hidden here, so you can find them yourself:

```text
excited: Hi!
snippet A: (…, …)
snippet B: (…, …)
snippet C: (…, …)
snippet D: (…, …)
1 star: *
5 stars: *****
shelves for 8 letters: 1
shelves for 9 letters: 2
shelves for 100 letters: 5
shelves for 1000 letters: 8
```

## The two places

| | Stack: a stack of plates | Heap: a warehouse |
|---|---|---|
| What's there? | Numbers, `bool`, `char`, arrays and tuples of them, and the three numbers of every `String` | The letters of every `String` |
| Size | Known before the program runs | Can grow while the program runs |
| When does it go away? | When the function ends | That's the big topic of Day 32 |

The sizes are for a 64-bit computer, and that's almost every computer today.

## If you get stuck

- *cannot borrow `text` as mutable, as it is not declared as mutable* (E0596): the word "borrow" gets its own day (Day 37). The `help` line already shows the fix: the text changes, so it needs `mut`.
- *expected `char`, found `&str`* (E0308): `push` adds one character, with single quotes: `'*'`.
- Not sure about a size? Ask Rust: `println!("{}", size_of::<char>());`
- Challenge: `String::new()` has no shelf yet, so its capacity is 0. The first `push` gets the first shelf, and that one counts too.
- Challenge, for 8 letters it says 8: you count every letter. Only count when `capacity()` is a new number, and then remember the new one.
- Challenge, for 9 letters it says 1: look at the capacity **after** the `push`, not before.

Solutions are published on the `solutions` branch 7 days after the video.
