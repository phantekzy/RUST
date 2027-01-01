// Thinking in terms of lifetimes :
// In this example, we've specified a lifetime parameter 'a for the parameter x and ther
// return type, but not for the parameter y, because the lifetime of y does not have any
// relationship with with the lifetime of x or the return value.
// When returning a reference from a function, the lifetime parameter for the return type needs to
// match the lifetime parameter for one of the parameters. If the reference returned does not refer
// to one of the parameters, it must refer to a value created within this function, which would be a
// dangling reference because the value will go out of scope at the end of the function.
//
// This attempted implementation of the longest function won't compile :
// longest function
fn longest<'a>(x: &str, y: &str) -> &'a str {
    let result = String::from("Really long string");
    result.as_str()
} // Even though we've specified a lifetime parameter 'a for the return type, this implementation
// will fail to compile because the return value lifetime is not related to the lifetime of the
// parameters at all.
// The problem is that result goes out of scope and gets cleaned up at the end of the longest
// function. We're also trying to return a reference to result from the function. There is no way we
// can specify lifetime parameters that would change the dangling referencer. In this case, the best
// fix would be to return an owned data type rather than a reference so the calling function is then
// responsible for cleaning up the value.
// Ultimately, lifetime syntax is about connecting the lifetimes of various parameters and return
// values of functions. Once they're connected, Rust has enough information to allow memory-safety
// operations and disallow operations that would create dangling pointers or otherwise violate
// memory-safety.
// Main function
fn main() {}
