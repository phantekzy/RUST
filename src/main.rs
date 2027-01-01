// Thinking in terms of lifetimes :
// longest function
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    let result = String::from("Really long string");
    result.as_str()
}

// Main function
fn main() {}
