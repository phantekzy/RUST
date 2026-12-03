// Generic Lifetimes in Functions
// Let's write a function that returns the longer of two string slices. This function will take two
// string slices and return a string slice. After we've implemented the longest function, this code
// should print the longest string is abcd.
//
// NOTE we want the function to take string slices, which are references, because we don't want the
// longest function to take ownership of its parameters. We want to allow the function to accpet
// slices of a String as well as string literals.
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
} // An implementation of the longest function that returns the longer of two string slices but does
// not yet compile. Instead we get the following error that talks about Lifetimes :
// ----  expected named lifetime parameter -----
// help: consider introducing a named lifetime parameter
// The help text reveals that the return type needs a generic lifetime parameter on it because Rust
// can't tell wheter the reference being returned refers to x or y.
// Actually, we don't know either, because the if block in the body of this function returns a
// reference to x and the else block returns a reference to y!
// When we're defining this function, we don't know the concrete values that will be passed into
// this function, so we don't know whether the if case or the else case will execute. We also don't
// know the concrete lifetimes of the references that will be passed in, so we can't look at the
// scopes as we did in the past examples to determine wheter the refernece we return will always be
// valid. The borrow checker can't determine this either, because it doesn't know how the lifetimes
// of x and y relate to the lifetime of the return value.
// To fix this error, we'll add generic lifetime parameters that define the relationship between the
// references so the borrow checker can perform its analysis.

//
// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(string1.as_str(), string2);
    println!("The longest string is {result}");
}
// A main function that calls the longest function to find the longest of two string slices
