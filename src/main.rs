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
// These aren't rules for programmers to follow; they're a set of particular cases that the compiler
// will consider, and if our code fits these cases, we don't need to write the lifetimes explicitly.
// The elision rules don't provide full inference. If Rust deterministically applies the rules but
// there is still ambiguity as to what lifetimes the references have, the compiler won't guess what
// the lifetime of the remaining references should be. In this case, instead of guessing, the
// compiler will give us an error that we can resolove by adding the lifetime annotations that
// specify how the references relate to each other.
// Lifetimes on functions or method parameters are called "input lifetimes" and lifetimes on return
// values are called "output lifetimes".
// The compiler uses three rrules to figure out what lifetimes references have when there aren't
// explicit annotations. The first rule applies to input lifetimes, and the second and third rules
// apply to output lifetimes. If the compiler gets to the end of the three rules and there are still
// references for which it can't figure out lifetimes, the compiler will stop with an error.
// These rules apply to fn definitions as well impl blocks.
// The first rule is that each parameter that is a reference gets its own lifetime parameter. In
// other words, a function with one parameter gets one lifetime parameter: fn foo<'a>(x:&'a i32); a
// function with two parameters gets two separate lifetime parameters: fn foo<'a,'b>(x:&'a i32 , y:&'b i32);
// and so on.
// The second rule is if there is exactly one input lifetime parameter, that lifetime is assigned to
// all output lifetime parameters: fn foo<'a>(x:&'a i32) -> &'a i32.
// The third rule is if there are multiple input lifetime parameters, but one of them is &self or
// &mut self because this is a method, the lifetime of self is assigned to all output lifetime
// parameters. This third rule makes methods much nicer to read and write because fewer symbols are
// necessary.
// Let's pretend we're the compiler. we'll apply  these rules to figure out what the lifetimes of
// ther referenfces in the signature of the first_word function are.
// The signature starts without any lifetimes associated with the referenfces :
// Main function
fn main() {}
