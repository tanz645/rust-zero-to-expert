# Rust: Zero → Expert · Exercises

One folder per lesson day. Each has a `README.md` with the tasks and a starter crate.

| Day | Lesson | Video | Exercise |
|---|---|---|---|
| 1 | Why learn Rust? How your code actually runs | [▶ Watch](https://www.youtube.com/watch?v=ZkK9lSg8sHg) | [`day001_why_rust`](day001_why_rust) |
| 2 | Install Rust & write your first program | [▶ Watch](https://www.youtube.com/watch?v=1Fr9lXlpKRY) | [`day002_install_rust`](day002_install_rust) |
| 3 | The Cargo workflow: check, run, fmt, clippy & test | [▶ Watch](https://www.youtube.com/watch?v=ufgvI7LQ6L4) | [`day003_cargo`](day003_cargo) |
| 4 | Anatomy of a Rust program & comments | [▶ Watch](https://www.youtube.com/watch?v=1xdVQSOrFA8) | [`day004_anatomy`](day004_anatomy) |
| 5 | Printing & placeholders: println!, format!, eprintln! | [▶ Watch](https://www.youtube.com/watch?v=PO5e7TG11Ks) | [`day005_printing`](day005_printing) |
| 6 | Formatting like a pro: width, alignment, decimals, hex & binary | [▶ Watch](https://www.youtube.com/watch?v=eNKRhjF0ZVw) | [`day006_formatting`](day006_formatting) |
| 7 | Debug vs Display: {:?}, {:#?} & your own types | [▶ Watch](https://www.youtube.com/watch?v=l5vXUtH5k8g) | [`day007_debug_display`](day007_debug_display) |
| 8 | Build: a receipt printer (the Module 1 project) | [▶ Watch](https://www.youtube.com/watch?v=7mQkwra95uY) | [`day008_receipt`](day008_receipt) |
| 9 | Variables & mutability: let, let mut, += and the warnings | [▶ Watch](https://www.youtube.com/watch?v=-miNR1zDcB0) | [`day009_variables`](day009_variables) |
| 10 | Scope & shadowing: blocks, let twice, declare first & freezing | [▶ Watch](https://www.youtube.com/watch?v=FcG-lCekr98) | [`day010_scope`](day010_scope) |
| 11 | Integers & overflow: i8 to u128, MIN/MAX, checked, wrapping & saturating | [▶ Watch](https://www.youtube.com/watch?v=PG5GJ3sq62A) | [`day011_integers`](day011_integers) |
| 12 | Floats, bool & char: f64 vs f32, 0.1 + 0.2, bool, char & bit operators | [▶ Watch](https://www.youtube.com/watch?v=p8_dNa5K8zI) | [`day012_primitives`](day012_primitives) |
| 13 | Tuples: (f64, i32, bool), t.0, destructuring with let & returning two values | [▶ Watch](https://www.youtube.com/watch?v=F4XI1ngFCzI) | [`day013_tuples`](day013_tuples) |
| 14 | Arrays & slices: [i32; 5], indexes from 0, get, slices like &xs[1..4], iter, sum, max & reverse | [▶ Watch](https://www.youtube.com/watch?v=5EsSV9_8aeA) | [`day014_arrays`](day014_arrays) |
| 15 | Casting, literals, inference & aliases: as, 300 as u8, 9.99 as i32, 255u8, 0xff, type & usize indexes | [▶ Watch](https://www.youtube.com/watch?v=Xn9pIgGQYFQ) | [`day015_casting`](day015_casting) |
| 16 | const vs static vs let: a const's type & CAPITAL name, E0435, E0070, static, no let above fn main, [0; SLOTS] | [▶ Watch](https://www.youtube.com/watch?v=6qr0FpJ-Ms4) | [`day016_constants`](day016_constants) |
| 17 | 🛠 Build: a unit converter: const, functions that give back an f64, rows as tuples, widths, round() before as | [▶ Watch](https://www.youtube.com/watch?v=nZ1KaEOMEak) | [`day017_unit_converter`](day017_unit_converter) |
| 18 | Expressions vs statements: a block is a value, the last line has no `;`, `()`, E0308, no `return` needed | [▶ Watch](https://www.youtube.com/watch?v=vqyYTQPmZnA) | [`day018_expressions`](day018_expressions) |
| 19 | if & else: only a bool, else if, `let x = if …`, every road the same type, E0317, no `? :` needed | [▶ Watch](https://www.youtube.com/watch?v=-m7KWNbZAAM) | [`day019_if_else`](day019_if_else) |
| 20 | loop, labels & break: `continue`, loops in loops, `break 'outer`, `let x = loop { … break n; … }` | [▶ Watch](https://www.youtube.com/watch?v=KhhDeaPqnV0) | [`day020_loops`](day020_loops) |
| 21 | while, for & ranges: `1..10` vs `1..=10`, how each loop works, an empty range, `.rev()`, `.step_by(2)`, FizzBuzz | [▶ Watch](https://www.youtube.com/watch?v=TYp21MONfDE) | [`day021_for_ranges`](day021_for_ranges) |
| 22 | match: how it picks an arm, `_`, E0004, the order of the arms, `let x = match …`, `1..=5`, `6 \| 7`, tuples, a small calculator | [▶ Watch](https://www.youtube.com/watch?v=6nAujmpTABI) | [`day022_match`](day022_match) |
| 23 | match guards: a name in a pattern, `n if n % 2 == 0`, why guards don't count, the order of guards, `age @ 13..=19`, `day @ (6 \| 7)`, a roller coaster check | [▶ Watch](https://www.youtube.com/watch?v=wygmzd_LA1Y) | [`day023_match_guards`](day023_match_guards) |
| 24 | `if let`, `let … else` and `while let`: take the value out of `Some`, E0005, an else that leaves, a phone battery | [▶ Watch](https://www.youtube.com/watch?v=Vf0xxZhACgs) | [`day024_if_let`](day024_if_let) |
| 25 | 🛠 Build: a number guessing game. Read the keyboard, `parse`, `Ok` and `Err`, and your first crate: `rand` | [▶ Watch](https://www.youtube.com/watch?v=-g3SH7DWd7Y) | [`day025_guessing_game`](day025_guessing_game) |
| 26 | Functions: your own `fn`, parameters, `-> i32`, the signature, E0061, a missing arrow, leaving early with `return`, a pizza bill | [▶ Watch](https://www.youtube.com/watch?v=0lvYVqtv4Pg) | [`day026_functions`](day026_functions) |
| 27 | Leave early: `return;`, checks first instead of `if` inside `if`, functions that never come back (`-> !`), `panic!`, doc comments | [▶ Watch](https://www.youtube.com/watch?v=zGcwsiv6l_w) | [`day027_leave_early`](day027_leave_early) |
| 28 | Think like a programmer: understand, by hand, steps in words, Rust, check. Digit sum, palindromes, finding a mistake round by round | [▶ Watch](https://www.youtube.com/watch?v=tDYcW3681DY) | [`day028_think_first`](day028_think_first) |
| 29 | Build: a math toolkit. Factorial, Fibonacci, prime numbers and gcd, and one function that uses another | [▶ Watch](https://www.youtube.com/watch?v=fmYALU8ICAQ) | [`day029_math_toolkit`](day029_math_toolkit) |
| 30 | Phase 1 checkpoint: a quiz, and a calculator you can talk to, with one small function for each job | [▶ Watch](https://www.youtube.com/watch?v=Tf-zokDLkeQ) | [`day030_calculator`](day030_calculator) |
| 31 | Stack and heap: where your values live, why every `String` variable is 24 bytes, and a worksheet to draw the memory | [▶ Watch](https://www.youtube.com/watch?v=TacXaQcICZM) | [`day031_stack_heap`](day031_stack_heap) |
| 32 | Ownership: one owner for every value, what a move is, and how to fix "borrow of moved value" | [▶ Watch](https://www.youtube.com/watch?v=HJUk82wAg84) | [`day032_ownership`](day032_ownership) |
| 33 | Copy and clone: why a number is copied and a `String` moves, when to clone, and an undo key | [▶ Watch](https://www.youtube.com/watch?v=7kLLzjsz9E0) | [`day033_copy_clone`](day033_copy_clone) |
| 34 | Drop: who cleans up and when, last in first out, leaving early with `drop()`, and lights that turn themselves off | [▶ Watch](https://www.youtube.com/watch?v=t1eaDDSWnhg) | [`day034_drop`](day034_drop) |
| 35 | Ownership and functions: give a `String` away, get it back, take out one part, and a card that everybody signs | [▶ Watch](https://www.youtube.com/watch?v=jzhFaIkINW8) | [`day035_give_back`](day035_give_back) |
| 36 | Build: fix the compiler, ten ownership puzzles with three questions and four tools | [▶ Watch](https://www.youtube.com/watch?v=AM1UeDMyMyQ) | [`day036_fix_the_compiler`](day036_fix_the_compiler) |
| 37 | References and borrowing: lend a value with `&`, keep it, and find the longest song in a playlist | [▶ Watch](https://www.youtube.com/watch?v=9TjEY5VkP9E) | [`day037_borrow`](day037_borrow) |
| 38 | `&mut` and one strict rule: many readers or one writer, the star `*`, and five broken programs to fix | [▶ Watch](https://www.youtube.com/watch?v=SMqE9WuvuAg) | [`day038_one_writer`](day038_one_writer) |
| 39 | Read borrow checker errors like a story: the loan, the problem and the last use, with E0505, E0506 and E0597 | [▶ Watch](https://www.youtube.com/watch?v=yhsLus1DBfI) | [`day039_read_errors`](day039_read_errors) |
| 40 | Slices: borrow only a part of a text or a list with `&str` and `&[i32]`, and find the first and the last word | [▶ Watch](https://www.youtube.com/watch?v=0aovm30F_RI) | [`day040_slices`](day040_slices) |
| 41 | The word `ref`: look into a box without taking anything out, with `ref`, `ref mut` and `&` in a pattern | [▶ Watch](https://www.youtube.com/watch?v=JaDzb1cQ7D4) | [`day041_ref_pattern`](day041_ref_pattern) |
| 42 | Build a text analyzer: count words, find the longest one, and find words that you can read backwards | [▶ Watch](https://www.youtube.com/watch?v=ub7_HNiPoys) | [`day042_text_analyzer`](day042_text_analyzer) |
| 43 | Structs: make your own types, fill in the fields, change them, and copy the rest with two dots | [▶ Watch](https://www.youtube.com/watch?v=FkZiGJniPPA) | [`day043_structs`](day043_structs) |

```bash
cargo run -p day001_why_rust      # run a lesson's program
cargo test -p day003_cargo        # check a lesson's exercises (from Day 3 on)
cargo test -p m1_invoice          # check a module's homework
```

The toolchain is pinned in `rust-toolchain.toml` so compiler messages match the videos.
From Day 3 on, starter code may contain warnings, messy formatting or failing tests **on purpose**: that's the exercise.
So run commands for one lesson at a time with `-p dayNNN_…`, not for the whole workspace.
Solutions are published on the `solutions` branch 7 days after each video.

## Homework

At the end of each module there's a small project to do on your own, with a spec, a rubric and tests. No video: it's all in the README.

| Module | Project | Folder |
|---|---|---|
| 1 · Hello World & printing (Days 4–8) | Invoice generator: five items lined up, subtotal, tax and total, and a debug dump | [`homework/m1_invoice`](homework/m1_invoice) |
| 2 · Variables & primitive types (Days 9–17) | Personal finance calculator: compound interest, a loan's monthly payment, and a bank balance with `checked_` | [`homework/m2_finance`](homework/m2_finance) |
| 3 · Expressions & control flow (Days 18–25) | ATM simulator: a menu loop, deposits and withdrawals with rules, and an answer for every wrong input | [`homework/m3_atm`](homework/m3_atm) |
| 4 · Functions & problem solving (Days 26–30) | Tic-tac-toe for two players: a board, turns, 8 ways to win, and a draw | [`homework/m4_tictactoe`](homework/m4_tictactoe) |
| 4 · Functions & problem solving (Days 26–30) | Number converter: decimal to binary and hex, and binary back to decimal by hand | [`homework/m4_converter`](homework/m4_converter) |
| 5 · Memory & ownership (Days 31–36) | Ownership journal: draw who owns what in ten small programs, and check your answers | [`homework/m5_journal`](homework/m5_journal) |
| 6 · Borrowing (Days 37–42) | Text tools without a clone: big first letters, words in reverse, and the longest hidden palindrome | [`homework/m6_string_utils`](homework/m6_string_utils) |

Not affiliated with the Rust Foundation. Some examples are adapted from
[Rust by Example](https://doc.rust-lang.org/rust-by-example/) (MIT/Apache-2.0).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option. You are free to copy, change and reuse the exercises and your solutions.

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion
in this repository, as defined in the Apache-2.0 license, shall be dual licensed as above,
without any additional terms or conditions.
