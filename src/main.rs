// Generic Lifetimes in Functions
// Let's write a function that returns the longer of two string slices. This function will take two
// string slices and return a string slice. After we've implemented the longest function, this code
// should print the longest string is abcd.
//
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}
// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
}
