//! Day 29 · Math toolkit
//! Four small tools. First the idea by hand, then the Rust. Check your work with:  cargo test -p day029_math_toolkit

// Warm-up · cargo run: this doesn't compile. What's the answer when nobody divided n?
fn is_prime(n: i32) -> bool {
    if n < 2 {
        return false;
    }
    for number in 2..n {
        if n % number == 0 {
            return false;
        }
    }
}

// 1 · power(2, 3) is 2 * 2 * 2 = 8. Multiply by base again and again, "times" times.
//     And power(7, 0) is 1. (Think of factorial: what does the product start with?)
fn power(base: i32, times: i32) -> i32 {
    base * times
}

// 2 · How many numbers divide n? 12 has six: 1, 2, 3, 4, 6 and 12.
fn count_divisors(n: i32) -> i32 {
    n
}

// 3 · The next prime number after n. After 13 comes 17. Let is_prime do the hard part!
fn next_prime(n: i32) -> i32 {
    n
}

// Challenge · A much faster gcd. The gcd from the video has to try every number, one by one.
//     This idea needs only a few rounds, even for huge numbers. By hand, for 48 and 18:
//         48 and 18:  48 % 18 is 12
//         18 and 12:  18 % 12 is 6
//         12 and 6:   12 % 6 is 0
//         6 and 0:    the second number is 0, so the answer is 6
fn gcd(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

fn main() {
    println!("is 1 prime? {}", is_prime(1));
    println!("is 91 prime? {}", is_prime(91));
    println!("is 97 prime? {}", is_prime(97));

    println!("2 to the power of 10: {}", power(2, 10));
    println!("5 to the power of 3: {}", power(5, 3));
    println!("7 to the power of 0: {}", power(7, 0));

    println!("12 has {} divisors", count_divisors(12));
    println!("13 has {} divisors", count_divisors(13));
    println!("1 has {} divisors", count_divisors(1));

    println!("the next prime after 13: {}", next_prime(13));
    println!("the next prime after 20: {}", next_prime(20));
    println!("the next prime after 89: {}", next_prime(89));

    println!("gcd of 48 and 18: {}", gcd(48, 18));
    println!("gcd of 5 and 7: {}", gcd(5, 7));
    println!("gcd, huge numbers: {}", gcd(2_000_000_000, 1_500_000_000));
}
