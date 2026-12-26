# 🏠 Module 3 homework · ATM simulator

After [Day 25](../../day025_guessing_game), you know `if`, loops, `match`, `if let` and `let … else`, and you can read what somebody types.
Now build a cash machine: a menu that keeps going, a balance that follows the rules, and an answer for every wrong input.

Everything you need is from Modules 1 to 3 (Days 4 to 25), plus one new method, `next`:
**`lines.next()` gives you the next line that's typed**: `Some(Ok(text))`, or `None` when there are no more lines.
The starter already uses it in a `while let`. You'll use it again inside the loop, to ask for an amount.

[`src/main.rs`](src/main.rs) prints the menu and reads the choices.
The tests in [`tests/atm.rs`](tests/atm.rs) are six customers. They tell you when you're done.

## The spec

The balance starts at 100. The lines with a `>` are what the customer types (you won't see the `>` on your screen):

```text
=== RUST BANK ===
1 balance · 2 deposit · 3 withdraw · 4 quit
> 1
Balance: 100
> 2
Deposit how much?
> 50
Balance: 150
> 3
Withdraw how much?
> 200
Not enough money
> 3
Withdraw how much?
> 40
Balance: 110
> 7
Please choose 1, 2, 3 or 4
> 4
Goodbye!
```

1. **The choice.** Turn the text into a number, and `match` it. For any other number, and for text that isn't a number, print `Please choose 1, 2, 3 or 4`.
2. **Balance and quit.** Choice 1 prints `Balance: 100`. Choice 4 prints `Goodbye!` and leaves the loop.
3. **Ask for an amount.** Choices 2 and 3 print `Deposit how much?` or `Withdraw how much?`, and read one more line:

   ```rust
   let Some(Ok(text)) = lines.next() else { break };
   ```

   When the amount isn't a whole number, print `Please type a whole number`. For 0, print `Nothing to do`. Then go back to the menu.
4. **Deposit.** Use `checked_add`. When the sum doesn't fit in a `u32`, print `That's too much money`, and the balance stays the same. Otherwise print the new balance.
5. **Withdraw.** The machine only has notes of 20: for 30, print `Only 20, 40, 60 and so on`. Then use `checked_sub`. When there isn't enough, print `Not enough money`, and the balance stays the same. Otherwise print the new balance.

The checks go in this order: a whole number, not 0, a multiple of 20, enough money. So 130 with a balance of 100 is `Only 20, 40, 60 and so on`.

Delete the line `(your balance is …)` from the starter when choice 1 works.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m3_atm` |
| ✅ The right tools | `match` for the menu, `let … else` for the input, and `checked_add` and `checked_sub` for the money | Read your code: is there a plain `+` or `-` on the balance? |
| ✅ Never crashes | No input can stop it with an error | Play with it: `cargo run -p m3_atm`, and type the strangest things you can think of |
| ✅ Clean | No warnings, and clippy is happy | `cargo clippy -p m3_atm -- -D warnings` |
| ✅ Tidy | Formatted the Rust way | `cargo fmt -p m3_atm`, then `cargo fmt --check -p m3_atm` |

## If you get stuck

- *cannot assign twice to immutable variable `balance`* (E0384): the balance changes now, so it needs `mut`.
- *non-exhaustive patterns* (E0004): your `match` needs a last arm, `_`, for every other choice.
- *borrow of moved value: `lines`* (E0382): you changed the loop to a `for`. Keep the `while let` from the starter, so you can still call `lines.next()` inside it.
- *attempt to subtract with overflow* when you run it: you wrote `balance - amount`. Use `checked_sub`.
- The balance doesn't change: save the new number, `balance = left;`.
- Is it a multiple of 20? `amount % 20 == 0`, like in FizzBuzz on Day 21.

Solutions are published on the `solutions` branch 7 days after the Day 25 video.
