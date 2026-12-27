// Thinking in terms of lifetimes :
// The way in which we do specify lifetime parameters depends on what our function is doing.For
// example, if we changed the implementation of the longest function to always return the first
// parameter rather than the longest string slice, we wouldn't need to specify a lifetime on the y
// parameter.
// longest function
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// Main function
fn main() {}
