# Day 43 · Structs

▶ Video: [Day 43 on YouTube](https://www.youtube.com/watch?v=FkZiGJniPPA) · 📗 Rust by Example: [Structures](https://doc.rust-lang.org/rust-by-example/custom_types/structs.html)

You make your own types: a book, a person, a player, a sound, and a room.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/structs.rs`](tests/structs.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day043_structs` | It doesn't compile: the book is missing a field |
| ● ● ○ Practice | `cargo run -p day043_structs` | `birthday`: change a field |
| ● ● ○ Practice | | `new_player` and `mute`: a function that makes a player, and a copy with one difference |
| ● ● ● Challenge | `cargo test -p day043_structs` | `is_inside`: does a point lie inside the room? All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day043_structs
```

When it's all done, `cargo run -p day043_structs` prints:

```text
book: Dune, 412 pages
happy birthday, Ada!
birthday: Ada is 37
a new player: Bob
player: Bob, 0 points, 3 lives
a new player: Cleo
player: Cleo, 0 points, 3 lives
sound: 70, 5, true
room: from 1, 2
room: to 6, 5
inside 3, 4: true
inside 1, 5: true
inside 0, 3: false
inside 7, 3: false
inside 3, 1: false
inside 3, 6: false
```

## The three kinds of structs

| Kind | Looks like this | Read a part | When? |
|---|---|---|---|
| With names | `struct Point { x: i32, y: i32 }` | `point.x` | Almost every time |
| Tuple struct | `struct Color(i32, i32, i32);` | `color.0` | Small things with a clear order |
| Unit struct | `struct Marker;` | – | You only need a name |

## If you get stuck

- *missing field `pages`* (E0063): every field needs a value. Write field, colon, value, and a comma at the end.
- `birthday`: change the field with a dot: `person.age += 1`. If you write `let mut age = person.age`, you only change a copy.
- `new_player`: the field and the variable have the same name, so `name` alone is enough.
- *mismatched types* (E0308), with *expected `Player`, found `()`*: there's a semicolon behind the last `}`. Take it away, like on Day 18.
- `mute`: `..normal` goes last, and there's no comma behind it.
- `is_inside`: ask four questions. Is `x` big enough? Is `x` small enough? And the same two for `y`. If it's on the wall, it's inside, so you need `>=` and `<=`.

Solutions are published on the `solutions` branch 7 days after the video.
