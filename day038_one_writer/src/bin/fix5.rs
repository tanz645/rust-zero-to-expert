// Number 5 · Challenge. It should print:
//   Ada has 100
//   Ada has 70
//   Bob has 50
// Ada sends 30 to Bob. Three things are wrong here: what may send change, who may be changed,
// and when does the reader read? No clone, please.
struct Account(String, i32);

fn send(from: &Account, to: &Account, amount: i32) {
    from.1 -= amount;
    to.1 += amount;
}

fn show(account: &Account) {
    println!("{} has {}", account.0, account.1);
}

fn main() {
    let ada = Account(String::from("Ada"), 100);
    let bob = Account(String::from("Bob"), 20);
    let reader = &ada;
    send(&mut ada, &mut bob, 30);
    show(reader);
    show(&ada);
    show(&bob);
}
