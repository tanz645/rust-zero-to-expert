# Day 37 · References and borrowing

▶ Video: [Day 37 on YouTube](https://www.youtube.com/watch?v=9TjEY5VkP9E) · 📗 Rust by Example: [Borrowing](https://doc.rust-lang.org/rust-by-example/scope/borrow.html)

With one small `&`, you lend a value and keep it. Here you do that with songs: play one twice, compare two, add up a playlist, and find the longest one.
Open [`src/main.rs`](src/main.rs) and follow the comments. The tests in [`tests/borrow.rs`](tests/borrow.rs) tell you when you're done.

| Level | Command (run it from the repo folder) | Task |
|---|---|---|
| ● ○ ○ Warm-up | `cargo run -p day037_borrow` | It doesn't compile: `play` takes the song, but we want to hear it twice |
| ● ● ○ Practice | `cargo run -p day037_borrow` | `minutes`: rewrite it, so it only borrows the song |
| ● ● ○ Practice | | `same_artist` and `total`: compare two songs, and add up a playlist |
| ● ● ● Challenge | `cargo test -p day037_borrow` | `longest`: give back the title of the longest song. All 6 tests pass |

You're done when this prints `test result: ok. 6 passed`:

```bash
cargo test -p day037_borrow
```

When it's all done, `cargo run -p day037_borrow` prints:

```text
playing: Hello Rust
playing: Hello Rust
minutes: Long Road 4
same artist: false
same artist: true
total: 760 seconds
longest: Big Sky
still here: Long Road
```

## Read the first line of the function

| The first line | The call | After the call |
|---|---|---|
| `fn play(song: Song)` | `play(song)` | Your song is gone |
| `fn play(song: &Song)` | `play(&song)` | You still have it: it was only borrowed |

## If you get stuck

- *mismatched types* (E0308), with *expected `&Song`, found `Song`*: the function wants to borrow. Write `&` in front of the value in the call, too.
- `minutes`: only the number comes back now, so there's no tuple any more. In `main`, it's `let m = minutes(&song);`.
- `total`: `list` already is a reference, so `for song in list` only borrows the songs. Another `&` in front of it doesn't compile.
- `longest`: remember the best song so far. It's enough to remember a reference: `let mut best = &list[0];`.
- *cannot move out of `best.title` which is behind a shared reference* (E0507): you've only borrowed the song, so you can't take its title away. Give back a copy: `.clone()` (Day 33).

Solutions are published on the `solutions` branch 7 days after the video.
