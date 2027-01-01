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
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    let result = String::from("Really long string");
    result.as_str()
}

// Main function
fn main() {}
