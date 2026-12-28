# 🏠 Module 5 homework · Ownership journal

Can you see who owns what, just by reading? In this homework you don't write a program. You read ten small ones, and you draw what happens in memory. After that, ownership errors look a lot less scary.

Everything you need is from Module 5 (Days 31 to 36). Take a pen and paper, and about 40 minutes.

## The task

1. Open [`JOURNAL.md`](JOURNAL.md). It has one finished example, and ten programs for you.
2. For each program, go line by line: what happens, and who owns the text now?
3. Draw the stack and the heap at the line `// HERE`.
4. Write two answers for each program into [`src/main.rs`](src/main.rs): the owner (or `"nobody"`), and how many texts are on the heap.

Check your answers from the repo folder:

```bash
cargo test -p m5_journal
```

There's one test for each program. If an answer is wrong, the test gives you a hint, and tells you which day to look at again.

## Rubric

| | Check | How |
|---|---|---|
| ✅ Correct | All 10 tests pass | `cargo test -p m5_journal` |
| ✅ Drawn | You have ten drawings, each with a stack, a heap and an arrow from the owner | Look at your paper |
| ✅ Explained | You can say why, in one sentence for each program | Tell a friend, or a rubber duck 🦆 |

## If you get stuck

- Does a **function** get the text? Then the call is a move, and the owner is now the parameter.
- Is there a **closing brace**? Every owner that was made inside that block goes away, and its text does, too.
- Is there a **clone**? Then there are two texts, and each one has its own owner.
- Is the **same name** used twice with `let`? Those are two different variables.
- Still not sure? Copy the program into a new project, and add `println!("{a}");` at the line `HERE`. If it doesn't compile, `a` isn't the owner any more.

Want more? Write an eleventh program yourself, and give it to a friend.

Solutions are published on the `solutions` branch 7 days after the Day 36 video.
