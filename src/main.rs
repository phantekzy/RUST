// Thinking in terms of lifetimes :
// The way in which we do specify lifetime parameters depends on what our function is doing.For
// example, if we changed the implementation of the longest function to always return the first
// parameter rather than the longest string slice, we wouldn't need to specify a lifetime on the y
// parameter.

// In this example, we've specified a lifetime parameter 'a for the parameter x and the return
// type, but not for the parameter y, because the lifetime y does not have any relationship whith
// the lifetime of x of the return value.
// When returning a reference from a function, the lifetime parameter for the return type needs to
// match  the lifetime parameter for on of the parameters. If the reference returned does not refer
// to one of the parameters, it must refer to a value created whitin this function, which would ne a
// dangling reference because the value will go out of scope at the end of the function.

// longest function
fn longest<'a>(x: &'a str, y: &str) -> &'a str {
    let result = String::from("Really long string");
    result.as_str()
}
// Here, even though we've specified a lifetime parameter 'a for the return type, this
// implementation will fail to compile because the return value lifetime is not related to the
// lifetime of the parameters at all.

// Main function
fn main() {}
