//! Day 17 · Build: a unit converter
//! Module 2, put together. Check your work with:  cargo test -p day017_unit_converter

const KM_PER_MILE: f64 = 1.609_344;
const KG_PER_POUND: f64 = 0.453_592_37;

fn km_to_mi(km: f64) -> f64 {
    km / KM_PER_MILE
}

fn kg_to_lb(kg: f64) -> f64 {
    kg / KG_PER_POUND
}

fn c_to_f(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

// 1 · Finish lb_to_kg: pounds to kilograms. One pound is KG_PER_POUND kilograms.
fn lb_to_kg(lb: f64) -> f64 {
    lb
}

// 2 · Finish f_to_c: Fahrenheit to Celsius. Take away 32 first, then times 5, divided by 9.
//     (The brackets matter: work out f - 32.0 before you multiply.)
fn f_to_c(f: f64) -> f64 {
    f
}

fn main() {
    println!("{:=^33}", " UNIT CONVERTER ");
    let (what, km) = ("Bike ride", 25.0);
    println!("{what:12}{km:6.1} km = {:6.1} mi", km_to_mi(km));
    let (what, kg) = ("Backpack", 12.0);
    println!("{what:12}{kg:6.1} kg = {:6.1} lb", kg_to_lb(kg));

    // Warm-up · cargo run: this doesn't compile, because a whole number is used where a float
    //           should be. Find it, and fix it.
    let (what, c) = ("Oven", 180);
    println!("{what:12}{c:6.1} °C = {:6.1} °F", c_to_f(c));

    // These two rows use your functions from 1 and 2.
    let (what, lb) = ("Bowling ball", 16.0);
    println!("{what:12}{lb:6.1} lb = {:6.1} kg", lb_to_kg(lb));
    let (what, f) = ("Fever", 102.2);
    println!("{what:12}{f:6.1} °F = {:6.1} °C", f_to_c(f));

    // 3 · Add a row for a marathon, 42.195 km, as a tuple, like the bike ride. It prints:
    //     Marathon      42.2 km =   26.2 mi

    println!("{:-^33}", " US SPEED LIMITS ");
    // Challenge · Three US speed limits, in miles an hour. Write a function mi_to_km, above main,
    //             like km_to_mi but the other way. Then fill kmh with the three limits in km/h:
    //             mph[0], mph[1] and mph[2], each one rounded, then cast with as i32.
    let mph = [55.0, 65.0, 70.0];
    let kmh = [0, 0, 0];
    println!("{mph:?} mph = {kmh:?} km/h");
}
