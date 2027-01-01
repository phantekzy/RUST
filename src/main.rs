// Lifetime Elision
// We have learned that every reference has a lifetime and that we need to specify lifetime
// parameters for functions or structs that use references.
// However, we had in the past a function that compiles without lifetime annotation :
// First word function :
fn first_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    for (i, &item) in bytes.iter().enumerate() {
        if item == b' ' {
            return &s[0..1];
        }
    }
    &s[..]
}
// Main function
fn main() {}
