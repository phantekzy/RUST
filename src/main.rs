// Generic Lifetimes in Functions
// Lifetimes Annotation Syntax
// Lifetime annotations don't change how long any of the references live. Just as functions can
// accept any type when the signature specifies a generic type parameter, functions can accpet
// references with any lifetime by specifying a generic lifetime parameter. Lifetime annotations
// describe the relationships of the lifetimes of multiple references to each other without
// affecting the lifetimes.
// Lifetime annotations have a slightly unusual syntax: the names of lifetime parameters must start
// with a single quote(') and are usually all lowercase and very short, like generic types.
//
// Main function
fn main() {}
