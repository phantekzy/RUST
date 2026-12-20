// Lifetime Annotation Syntax :
// Lifetime annotations don't change how log any of the references live.
fn longest(x: &str, y: &str) -> &str {
    if x.len() > y.len() { x } else { y }
}

// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(&string1, string2);
    println!("The longest string is {}", result);
}
