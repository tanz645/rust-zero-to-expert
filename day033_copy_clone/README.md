# Day 33 · Copy and clone

▶ Video: [Day 33 on YouTube](https://www.youtube.com/watch?v=7kLLzjsz9E0) · 📘 The Book: [Variables and data interacting with clone](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html)

A number is copied, and a `String` moves. When you want a text twice, you write `.clone()`. Here you sort some types, remove clones that nobody needs, and build an undo key.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/copy_clone.rs`](tests/copy_clone.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day033_copy_clone` | It doesn't compile: the name should be on both sides of the badge |
| ● ● ○ Practice | | `simple_types` and `group_types`: is the type copied, or does it move? |
| ● ● ○ Practice | `cargo run -p day033_copy_clone` | `order`: it has three clones, but only one is needed |
| ● ● ● Challenge | `cargo test -p day033_copy_clone` | `type_keys`: build an undo key. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day033_copy_clone
```

When it's all done, `cargo run -p day033_copy_clone` prints this. The answers for the types are hidden here, so you can find them yourself:

```text
badge: Ferris | Ferris
simple types: […, …, …, …]
group types: […, …, …, …]
order: me: tea for 3, you: tea for 3
typed: help
typed: cat!
two undos: abd
```

## Copy, move or clone?

| | What happens | You write |
|---|---|---|
| Copy | The value is copied by itself, and you can use both | `let b = a;` with a number, `bool`, `char`, or a tuple or array of them |
| Move | Only the three numbers go to `b`, and `a` is empty | `let b = a;` with a `String`, or with something that has a `String` in it |
| Clone | All the letters are copied to a new shelf, and you can use both | `let b = a.clone();` |

## If you get stuck

- *use of moved value* (E0382): a `String` is used twice, but it moved away the first time. If you really need it twice, clone it the first time.
- *which does not implement the `Copy` trait*: the word "trait" comes later in the course. Today, read it as "this isn't a Copy type, so it moves".
- Not sure about a type? Decide first, and then let the compiler check it: make a variable of this type, write `let b = a;`, and print `a` after that.
- `order`: the price is a number, so it never needs a clone. And who's the last one to use `drink`? They can simply take it. `cargo clippy` finds one of the two clones for you.
- `type_keys`: you need a second `String` for the saved text, and it starts empty. Before every normal key: `saved = text.clone();`, and then push the key.
- *use of moved value: `saved`*: after the first undo, `saved` is empty, but the next round could need it again. Clone it there, too.

Solutions are published on the `solutions` branch 7 days after the video.
