// Lifetime Elision
// Lifetime Annotations in Method Definitions :
// When we implement methods on a struct with lifetimes, we use the same syntax as of generic type
// parameters. Where we declare and use the lifetime parameters depends on whether they're related
// to the strict fileds or the method parameters and return values.
// Lifetime names for struct fileds always need to be declared after the impl keyword and then used
// after the struct's name, because those lifetimes are part of the struct's type.
// In method signatures inside the impl block, references might be tied to the lifetime of
// references in the struct's fields, or they might be independent. In addition, the lifetime
// elision rules ofter make it so that lifetimes annotations aren't necessary in method signatures.
// Main function
fn main() {}
