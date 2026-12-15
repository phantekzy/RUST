// Generic Lifetimes in Functions
// Let's write a funtion that returns the longer of two string slices. This function will take two
// string slices and return a string slice. After we've implemented the longest function, the code
// in this example should print The longest string is abcd.
//
// If we try to implement the longest function as shown in this example, it won't compile.
fn longest<'a>(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
} // An implementation of the longest function that returns the longer of two string slices but does
// not yet compile
// Instead, we get the following errpr that talks about Lifetimes :
// ^ expected named lifetime parameter
// To fix this error, we'll add generic lifetime parameters that define the relationship between the
// references so the borrow checker can perform its analysis.

// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(&string1, string2);
    println!("The longest string is {}", result);
    // A main function that calls the longest function to find the longer of two string slices.
}
