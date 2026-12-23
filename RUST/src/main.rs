// Lifetime annotations in Functions Signatures :
// Now let's examine lifetime annotations in the context of the longest function
// As with generc type parameters, we need to declare generic lifetime parameters 
// inside angle brackets between the function namoe and the parameter list.
// The constrait we want to express in this signature is that all the references in the 
// parameters and the return value must have the same lifetime.
// We'll name the lifetime 'a and then add it to each reference
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}
// The longest function definition specifiying that all the references 
// in the signature must all have the same lifetime 'a.

// Main function
fn main() {
    let string1 = String::from("abcd");
    let string2 = "xyz";
    let result = longest(&string1, string2);
    println!("The longest string is {}", result);
}
