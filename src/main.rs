// Generic Lifetimes in Functions
// Let's write a funtion that returns the longer of two string slices. This function will take two
// string slices and return a string slice. After we've implemented the longest function, the code
// in this example should print The longest string is abcd.
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(&string1, string2);
    println!("The longest string is {}", result);
    // A main function that calls the longest function to find the longer of two string slices.
    //
    // Note that we want the function to take string slices, which are references,because we don't
    // want the longest function to take ownership of its parameters. We want to allow t he function
    // to accept slices of a String as well string literals.
}
