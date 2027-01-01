// Lifetime Annotations in Struct Definitions :
// It is possible for structs to hold references, But in that case we would need to add a lifetime
// annotation on every reference in the struct's definition.
// ImportantExcerpt Struct :
// A struct that holds a reference, so its definition needs a Lifetime annotation.
struct ImportantExcerpt<'a> {
    part: &'a str,
}
// Main function
fn main() {
    let novel = String::from("Call me Doudou, Some years ago...");
    let first_sentence = novel.split('.').next().expect("Could not find a '.");
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}
