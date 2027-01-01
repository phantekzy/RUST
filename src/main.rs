// Lifetime Elision
// We have learned that every reference has a lifetime and that we need to specify lifetime
// parameters for functions or structs that use references.
// However, we had in the past a function that compiles without lifetime annotation :
// First word function :
// fn first_word(s: &str) -> &str {
//     let bytes = s.as_bytes();
//     for (i, &item) in bytes.iter().enumerate() {
//         if item == b' ' {
//             return &s[0..1];
//         }
//     }
//     &s[..]
// } // A function we defined before that compiles without lifetime annotations, even though the
// parameter and return type are references
// The reason this function compiles without lifetime annotations is historical: in early versions
// of Rust, this code wouldn't have compiled because every reference needed an explicit lifetime. at
// that time, the function signature would have been like this :
fn first_word<'a>(s: &'a str) -> &'a str {}
// After writing a lot of Rust code, the Rust team found that Rust programmers were entering the
// same lifetime annotations over and over in particular situations. These situations were
// predictable and followed a few deterministic patterns. The develeopers programmed these patterns
// into the compiler's code so the borrow checker could infer the lifetimes in these situations and
// wouldn't need explicit annotations.
// This piece of Rust history is relevent because it's possible that more deterministic patterns
// will emerge and be added to the compiler. In the future, even fewer lifetime annotations might be
// required.
// The patterns programmed into Rust's analysis of references are called lifetime elision rules.
// Main function
fn main() {}
