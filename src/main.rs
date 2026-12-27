// Thinking in terms of lifetimes :
// The way in which we do specify lifetime parameters depends on what our function is doing.
// longest function
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// Main function
fn main() {}
