// Thinking in terms of lifetimes :
// longest function
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// Main function
fn main() {}
