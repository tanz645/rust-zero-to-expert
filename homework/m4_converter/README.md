# 🏠 Module 4 homework · Number converter

Computers count with only two digits, 0 and 1. That's binary. People who write programs often use hex, too, with 16 digits: 0 to 9, and then a to f.
Now build a tool that translates between them.

Everything you need is from Modules 1 to 4 (Days 4 to 30).
[`src/main.rs`](src/main.rs) prints the menu and reads one choice. The tests in [`tests/converter.rs`](tests/converter.rs) tell you when you're done.

## The spec

The lines with a `>` are what you type (you won't see the `>` on your screen):

```text
=== NUMBER CONVERTER ===
1 from decimal · 2 from binary · 3 quit
> 1
Decimal number?
> 42
binary 101010, hex 2a
> 2
Binary number?
> 101
decimal 5
> 2
Binary number?
> 102
Please type only 0 and 1
> 8
Please choose 1, 2 or 3
> 3
Bye!
```

1. **The menu.** Read a choice again and again. For any other number, and for text, print `Please choose 1, 2 or 3`. Choice 3 prints `Bye!` and leaves the loop.
2. **From decimal.** Read a `u64`, and print it with `{number:b}` and `{number:x}`, like on Day 6. If it isn't a whole number, print `Please type a whole number`.
3. **From binary.** Read a `u64` too: `101` is just a number whose digits are all 0 or 1. If it's something else, print `Please type only 0 and 1`. If it's fine, find the decimal number yourself, with `% 10` and `/ 10`.

Delete the last three lines of `main` from the starter (from `You chose …` on) when your menu works.

## Binary by hand

Take the digits from the end. The first one is worth 1, and every next one is worth double: 2, 4, 8, 16 and so on. For 1101:

| Round | Digit | Worth | Sum |
|---|---|---|---|
| 1 | 1 | 1 | 1 |
| 2 | 0 | 2 | 1 |
| 3 | 1 | 4 | 5 |
| 4 | 1 | 8 | **13** |

It's `digit_sum` from Day 28, with one more variable that doubles in every round.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m4_converter` |
| ✅ By hand | `to_decimal` does the work with `% 10` and `/ 10` | Read your code: is there one loop, and one variable that doubles? |
| ✅ Never crashes | No input can stop it with an error | Play with it: `cargo run -p m4_converter`, and type the strangest things you can think of |
| ✅ Clean | No warnings, and clippy is happy | `cargo clippy -p m4_converter -- -D warnings` |
| ✅ Tidy | Formatted the Rust way | `cargo fmt -p m4_converter`, then `cargo fmt --check -p m4_converter` |

## If you get stuck

- `is_binary(102)` is `true`? Check every digit, not only the last one. One wrong digit is enough to `return false`.
- *cannot assign to immutable argument* (E0384): copy it first, for example with `let mut rest = binary;`.
- 101 gives 101? You add the digits times 1, 10 and 100. They're worth 1, 2 and 4.
- 101010 gives 21? The first digit has to be worth 1, so double it at the end of the round, or start with 1.
- The program never stops: is `rest` divided by 10 in every round?
- *attempt to add with overflow*, or *attempt to multiply with overflow*: use `u64` for every number, not `i32`.

Solutions are published on the `solutions` branch 7 days after the Day 30 video.
