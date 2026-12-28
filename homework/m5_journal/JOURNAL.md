# Ownership journal

Ten small programs, and all of them compile. You're not looking for errors here. You're looking for the **owner**.

## How it works

For each program, go line by line, and write down who has the key to each text. Then draw the memory at the line `// HERE`: the stack on the left, the heap on the right, and an arrow from the owner to its text, like on [Day 31](../../day031_stack_heap).

Here's an example, finished:

```rust
fn main() {
    let a = String::from("Hi"); // 1
    let b = a; // 2
    let n = 5; // 3
    // HERE
    println!("{b} {n}"); // 4
} // 5
```

| Line | What happens | Who owns `Hi`? |
|---|---|---|
| 1 | A new text on the heap, and `a` gets the key | `a` |
| 2 | A move: the key goes from `a` to `b` | `b` |
| 3 | `n` is only a number, on the stack | `b` |
| 4 | Printing doesn't move anything | `b` |
| 5 | `b` goes away, so the text is cleaned up | nobody |

```text
 STACK            HEAP
 n: 5
 b: ───────────▶  Hi
 a: (moved)
```

At the line `HERE`, the owner is **b**, and there's **1** text on the heap.

Now it's your turn. Write your two answers for each program into [`src/main.rs`](src/main.rs).

## 1 · A move

```rust
fn main() {
    let a = String::from("Ada");
    let b = a;
    // HERE
    println!("{b}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **Ada**? How many texts are on the heap?

## 2 · A clone

```rust
fn main() {
    let a = String::from("Ada");
    let b = a.clone();
    // HERE
    println!("{a} {b}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **the first Ada**? How many texts are on the heap?

## 3 · In a function

```rust
fn keep(text: String) {
    // HERE
    println!("{text}");
}

fn main() {
    let note = String::from("milk");
    keep(note);
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **milk**? How many texts are on the heap?

## 4 · After the function

```rust
fn keep(text: String) {
    println!("{text}");
}

fn main() {
    let note = String::from("milk");
    keep(note);
    // HERE
    println!("done");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **milk**? How many texts are on the heap?

## 5 · A round trip

```rust
fn back(text: String) -> String {
    text
}

fn main() {
    let list = String::from("eggs");
    let mine = back(list);
    // HERE
    println!("{mine}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **eggs**? How many texts are on the heap?

## 6 · A small block

```rust
fn main() {
    let cup = String::from("tea");
    {
        let guest = cup;
        println!("{guest}");
    }
    // HERE
    println!("done");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **tea**? How many texts are on the heap?

## 7 · A new value

```rust
fn main() {
    let mut best = String::from("fig");
    println!("{best}");
    let next = String::from("plum");
    best = next;
    // HERE
    println!("{best}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **plum**? How many texts are on the heap?

## 8 · Go early

```rust
fn main() {
    let a = String::from("Hi");
    let b = a.clone();
    drop(a);
    // HERE
    println!("{b}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **the Hi that is left**? How many texts are on the heap?

## 9 · Only one part

```rust
struct Pet {
    name: String,
    food: String,
}

fn main() {
    let pet = Pet {
        name: String::from("Milo"),
        food: String::from("fish"),
    };
    let tag = pet.name;
    // HERE
    println!("{tag} {}", pet.food);
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **Milo**? How many texts are on the heap?

## 10 · The shell game

```rust
fn main() {
    let a = String::from("tea");
    let b = String::from("milk");
    let c = a;
    let a = b;
    // HERE
    println!("{a} {c}");
}
```

| Line | What happens | Who owns the text? |
|---|---|---|
| | | |

At the line `HERE`: who owns **tea**? How many texts are on the heap?
