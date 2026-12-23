// Lifetime Annotation Syntax :
  // references with any lifetimes by specifying a generic lifetime parameter. Lifetime annotations .
// descript the relationships of the lifetimes of multiple references to each other without
// affectiong the lifetimes.
// Lifetimes annotations have a slightly unusual syntax: the names of lifetime parameters must start
// with a single quote and are usually all lowercase and very short, Like generric types. Most
// people use the name 'a.
// We place lifetime parameter annotations after the & of a reference , using a space to separate
// the annotation from the reference's type.
// Here are some examples: a reference to an i32 without a lifetime parameter, a reference to an i32
// that has a lifetime parameter named 'a, and a mutable reference to an i32 that also has the
// lifetimes 'a.
// &i32 -> a reference
// &'a i32 -> a reference with an explicit lifetime
// &'a mut i32 -> a mutable reference with an explicit lifetime
// Lifetime annotqtions by itself doen't have much meaning, because the annotations
//  are meant to tell Rust how generic lifetimes of multiple references relate
// to each other. For example, let's say we have a function with parameter first
// that is a referece to an i32 with lifetime 'a. The lifetime annotations indicate 
// that the references first and second must both live as long as that generic lifetime.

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
