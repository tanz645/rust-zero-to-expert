// Day 6 · Formatting like a pro
// Line up an order, round prices, and print numbers in other bases.
// Check your work with:  cargo test -p day006_formatting

fn main() {
    let width = 24;
    let day = 6;
    let sticker = 1.5;
    let shirt = 19.99;
    let plush = 12.0;
    let total = 3.0 * sticker + shirt + 2.0 * plush;

    // Warm-up · this line doesn't compile. Read the error, then fix the slot
    //           so it prints  ======== ORDER =========  (24 characters wide).
    println!("{:=^width}", " ORDER ");

    // 1 · Print  Day 006 : the day number, padded with zeros to 3 digits.

    // 2 · The order table. Line it up with widths, not typed spaces:
    //     name 12 wide on the left · quantity 4 wide on the right ·
    //     price 8 wide on the right, with 2 decimals.
    //       Item         Qty   Price
    //       Sticker        3    1.50
    //       T-shirt        1   19.99
    //       Ferris plush   2   12.00
    println!("{:<12}{:>4}{:>8}", "Item", "Qty", "Price");

    // 3 · A line of 24 dashes (use a dash as the fill), then the total:
    //     "Total" 16 wide on the left, the total 8 wide on the right, 2 decimals.
    //       ------------------------
    //       Total              48.49

    // 4 · Print 42 in binary, octal and hex, with their prefixes:
    //       42 = 0b101010 = 0o52 = 0x2a

    // Challenge · this course's orange is red 255, green 122, blue 61.
    //             Print it as a hex colour code:  #FF7A3D
}
