fn main() {
    // Immutable variable
    let x = 5;
    println!("x = {}", x);

    // Mutable variable
    let mut y = 10;
    println!("y before = {}", y);

    y += 5;
    println!("y after = {}", y);

    // Float
    let pi: f64 = 3.14159;

    // Boolean
    let is_learning = true;

    println!("pi = {}", pi);
    println!("is_learning = {}", is_learning);

    // Shadowing
    let z = "42";
    let z: u32 = z.parse().expect("Not a number!");

    println!("parsed z = {}", z);
}