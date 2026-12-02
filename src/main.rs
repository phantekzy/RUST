// Validating References with Lifetimes
// One detail we didn't discuss in "References and Borrowing" is that every reference in Rust has a
// lifetime, which is the scope for which that reference is valid. Most of the time, lifetimes are
// implicit and inferred, just like most of the time, types are inferred. We must annotate lifetimes
// when the lifetimes of References could be related in a few different ways.
// Rust requires us to annotate the relationships using generic lifetime parameter to ensure the
// actual references used at runtime will definitely be valid.
// Main function
fn main() {}
