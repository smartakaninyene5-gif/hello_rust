pub fn run() {
    // Move semantics
    let s1 = String::from("hello");
    let s2 = s1;

    println!("s2 = {}", s2);

    // Clone (deep copy)
    let s3 = String::from("world");
    let s4 = s3.clone();

    println!("s3 = {}, s4 = {}", s3, s4);

    // Borrowing (immutable reference)
    let s5 = String::from("Rust is great");
    let length = calculate_length(&s5);

    println!("\"{}\" has {} characters", s5, length);

    // TODO 5
    let word = first_word(&s5);
    println!("First word = {}", word);
}

fn calculate_length(s: &String) -> usize {
    s.len()
}

fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(pos) => &s[..pos],
        None => s,
    }
}

fn main() {
    run();
}