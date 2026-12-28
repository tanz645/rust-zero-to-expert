// Puzzle 8 · It should print:
//   Ada is here
//   Bob is here
//   Ada plays first
// The loop takes the whole team. What do you have to save before that? Clone only one name.
fn main() {
    let team = [String::from("Ada"), String::from("Bob")];
    for name in team {
        println!("{name} is here");
    }
    println!("{} plays first", team[0]);
}
