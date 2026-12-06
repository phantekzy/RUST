// Generic Lifetimes in Functions
// Lifetime Annotations in Function Signatures
// Now let's examine lifetime Annotations in the context of the longest function.
// As with generic type parameters, we need to declare generic Lifetime parameters insie angle
// brackets between the function name and the parameter list.
// The constraint we want to express in this signature is that all the references in the parameters
// and the return value must have the same lifetime.
// We'll name the lifetime 'a and then add it to each reference :
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
} // The longest function definition specifying that all the references in the signature must have
// the same lifetime 'a
// This code should compile and produce the result we want when we use it with the main function.
// The function signature now tells Rust that for some lifetime 'a, the function takes two
// parameters, both of which are string slices that live at least as long as lifetime 'a. The
// function signature also tells Rust that the string slice returned from the function will live at
// least as long as lifetime 'a. This constraints are what we want Rust to enforce. Remember, when
// we specify the lifetime parameters in this function signature, we're not changing the life time
// of any values passed in or returned. Rahter, we're specifying that the borrow checker should
// reject any values that don't adhere to these constraints. Note that the longest function doen't
// need to know exactly how long x and y will live, only that some scope can be substituted for 'a
// that will satisfy this signature.
// When annotating  lifetimes in Functions, the annotations go in the function signature, not in the
// function body. Rust can anlyze the code within the function without any help. However, when a
// function has references to or from code outside that function, it becomes almost impossible for
// Rust to figure out the lifetimes of the paramerters or return values on its own.
// The lifetimes might be different each time the function is called . This is why we need to
// annotate the lifetimes manually.
// When we pass concrete references to longest, the concrete lifetime that is substitued for 'a is
// the part of the scope  of x that overlaps with the scope of the y. In other words, the generic
// lifetime 'a will get the concrete lifetime that is equal to the smaller of the lifetimesof x and
// y. beccause we've annotated the returned reference with the same lifetime parameter 'a, the
// returned reference will also be valid for the length of the smaller of the lifetimes of x and y.
// let's look at how the lifetime annotations restrict the longest function by passing in references
// that have different concrete lifetimes.
// Main function
fn main() {
    // Next, let's try an example that shows that the lifetime of the reference in result must be
    // smaller lifetime of tthe two arguments. We'll move the declaration of the result variable
    // outside the inner scope but leave the assignment of the value to the result variiable inside
    // the scope with string2.
    // Then we'll move the println!("") that uses result outside the inner scope, after the inner
    // scope has ended.
    let string1 = String::from("long string is long");
    let result;
    {
        let string2 = String::from("xyz");
        result = longest(&string1, &string2);
    }
    println!("The longest string is {}", result);
    // Attempting to use result after string2 has gone out of scope
    // When we tru to compile this code, we'll get this error : ^^^^^^^^ borrowed value does not live long enough
    // The error shows that for result to be valid for the println! statement, string2 would need to
    // be valid until the end of the outer scope. Rust knows this because we annotated the lifetimes
    // of the function parameters and return the values using the same lifetime parameter 'a.
    // As humans, wee can look at this code and see that string1 is longer than string2 and
    // therefore result will contain a reference to string1. Because string1 has not gone out of
    // scope yet, a reference to string1 will still be valid for the println statement. However, the
    // compiler can't see that the reference is valid in this case. We've told Rust that the
    // lifetime of the reference returned by the longest function is the same as the smaller of the
    // lifetimes of the references passed in.
}
