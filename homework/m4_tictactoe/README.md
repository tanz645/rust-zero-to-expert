# 🏠 Module 4 homework · Tic-tac-toe for two players

After [Day 30](../../day030_calculator), you can read what somebody types, and you give every job its own function.
Now build a game: two players, one keyboard, nine squares.

Everything you need is from Modules 1 to 4 (Days 4 to 30).
[`src/main.rs`](src/main.rs) already draws the board. The tests in [`tests/tictactoe.rs`](tests/tictactoe.rs) play whole games, and tell you when you're done.

## The spec

X begins. The lines with a `>` are what the players type (you won't see the `>` on your screen):

```text
1 | 2 | 3
4 | 5 | 6
7 | 8 | 9
X, choose a square:
> 5
1 | 2 | 3
4 | X | 6
7 | 8 | 9
O, choose a square:
> 5
Please choose a free square, 1 to 9
1 | 2 | 3
4 | X | 6
7 | 8 | 9
O, choose a square:
```

1. **A move.** Turn the text into a number with `parse::<usize>()`, the type for a place in an array. Square 5 is `board[4]`, because an array starts at 0. Put the player's letter there, and then it's the other player's turn.
2. **Wrong choices.** For a square that's taken, for any other number, and for text, print `Please choose a free square, 1 to 9`. Then show the board and ask the same player again.
3. **Winning.** There are 8 ways to win: three rows, three columns and two diagonals. When a player wins, show the board one last time, print `X wins!` or `O wins!`, and stop.
4. **A draw.** When all nine squares are taken and nobody has won, show the board, print `It's a draw!`, and stop.

The order matters: the ninth move can win too. So look for a winner first, and then for a draw.

Delete the last line of `main` from the starter (`You typed …`) when the first move works.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 6 tests pass | `cargo test -p m4_tictactoe` |
| ✅ Small functions | `main` reads like the rules of the game | Read your code: can you say what each function does in one sentence? |
| ✅ Never crashes | No input can stop it with an error | Play with it: `cargo run -p m4_tictactoe`, and type the strangest things you can think of |
| ✅ Clean | No warnings, and clippy is happy | `cargo clippy -p m4_tictactoe -- -D warnings` |
| ✅ Tidy | Formatted the Rust way | `cargo fmt -p m4_tictactoe`, then `cargo fmt --check -p m4_tictactoe` |

## If you get stuck

- *cannot assign to `board[_]`, as `board` is not declared as mutable* (E0594): the board changes now, so it needs `mut`.
- *the type `[char]` cannot be indexed by `i32`* (E0277): a place in an array is a `usize`, so use `parse::<usize>()`.
- *index out of bounds* or *attempt to subtract with overflow*: check that the number is 1 to 9 **before** you use it.
- *expected `char`, found `&str`* (E0308): one character has single quotes, `'X'`.
- How do you know that a square is free? Its character isn't `'X'`, and it isn't `'O'`.
- Eight long conditions? Write one small function that checks three squares, and call it eight times.
- The function changes the board, but `main` still has the old one? A function gets its own copy of the array. So change the board in `main`.
- *nothing to read* in a test: the game went on after somebody had won.

Solutions are published on the `solutions` branch 7 days after the Day 30 video.
