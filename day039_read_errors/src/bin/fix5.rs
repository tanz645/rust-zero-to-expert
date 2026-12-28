// Number 5 · Challenge. It should print:
//   reading Dune
//   reading Emma
//   Dune has 599 pages left
//   for you: Dune
// Three errors in one program! Take them one by one, and start with the first one.
struct Book(String, i32);

fn read(book: &Book) {
    println!("reading {}", book.0);
}

fn give(book: Book) {
    println!("for you: {}", book.0);
}

fn main() {
    let mut dune = Book(String::from("Dune"), 600);
    let reader = &dune;
    dune.1 -= 1;
    read(reader);
    let next;
    {
        let emma = Book(String::from("Emma"), 400);
        next = &emma;
    }
    read(next);
    give(dune);
    println!("Dune has {} pages left", dune.1);
}
