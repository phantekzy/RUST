// Lifetime Annotations in Struct Definitions :
// It is possible for structs to hold references, But in that case we would need to add a lifetime
// annotation on every reference in the struct's definition.
// ImportantExcerpt Struct :
// A struct that holds a reference, so its definition needs a Lifetime annotation.
struct ImportantExcerpt<'a> {
    part: &'a str,
}
// The struct has one filed, part, that holds a string slice, which is a reference. As with generic
// data types, we declare the name of the generic lifetime parameter inside angle brackets after the
// name of the struct so we can use the lifetime parameter in the body of the struct definition.
// This annotation means an instnace of ImportantExcerpt can't outlive the reference it holds in its
// part field.
// The main function here creates an instnace of the ImportantExcerpt struct that holds a reference
// to the first sentence of the String owned by the variable novel. The data in novel exists before
// the ImportantExcerpt instance is created. In addition, novel doesn't go out of scope until after
// the ImportantExcerpt goes out of scope, so the refenrece in the ImportantExcerpt instnace is
// valid.
// Main function
fn main() {
    let novel = String::from("Call me Doudou, Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.");
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
