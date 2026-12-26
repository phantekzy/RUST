// Lifetime annotations in Functions Signatures :
// Now let's examine lifetime annotations in the context of the longest function
// As with generc type parameters, we need to declare generic lifetime parameters
// inside angle brackets between the function namoe and the parameter list.
// The constrait we want to express in this signature is that all the references in the
// parameters and the return value must have the same lifetime.
// We'll name the lifetime 'a and then add it to each reference

// longest function
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
} // The longest function definition specifying that all the references in the signature must have
// the same lifetime 'a.
//
// This code should compile and produce ther esult we want when we use it with the main function.
// The function signature now tells Rust that for some lifetime 'a, the function takes two
// parameters, both of which are string slices that live at least as long as lifetime 'a. The
// function signature also tells Rust that the string slice returned from the function will live at
// least as long as lifetime 'a. These constraits are what we want Rust to enforce. Remember, when
// we specify the lifetime parameters in this function signature, we're specifying that the borrow
// checker should reject any values that don't adhere to these constraints. Note that the longest
// function doesn't need to know exactly how long x and y will live, only that some scope can be
// substituted for 'a that will satisfy this signature.
// When annotating lifetimes in functions, the annotations go in the function signature, not in the
// function body. Rust can analyze the code within t he function without any help. How ever, when a
// function has references to or from code outside that function, it becomes almost impossible for
// Rust to figure out the lifetimes parameters or return values on its own.
// The lifetimes might be different each time the function is called. This is why we need to
// annotate the lifetimes manually.
// When we pass concrete references to longest, the concrete lifetime that is substituted for 'a is
// the part of the scope of x  that overlaps with the scope of y.
// In other words, the generic lifetime 'a will get the concrete lifetime that is equal to the
// smaller of the lifetimes of x and y. Because we've annotated the returned reference with the same
// lifetime parameter 'a, the returned reference will also be valid for the length of the smaller of
// the lifetimes of x and y.

// Main function
fn main() {
    // let's look at how the lifetimes annotations restrict the longest function by passing in
    // references that have different concrete lifetimes.
    let string1 = String::from("long string is long");
    {
        let string2 = "xyz";
        let result = longest(&string1, string2);
        println!("The longest string is {}", result);
    }
    // Using the longest function with references to String values that have different concrete lifetimes
    // In this example, string1 is valid until the end of the outer scope, string2 is valid until
    // the end of the inner scope, and result references something that is valid until the end of
    // the inner scope. When we run this code we will see that the borrow checker approves of this
    // code; it will compile and print the longest string is long string is long.
    //
    // Next, let's try an example that shows that the lifetimes of the reference in result must be
    // the smaller lifetime of the two arguments. We'll move the declaration of the result variable
    // outside the inner scope but leave the assignment of the value to the result variable inside
    // the scope with string2.
    // Then we'll move the println! that uses result outside the inner scope, after the inner scope
    // has ended.
}
