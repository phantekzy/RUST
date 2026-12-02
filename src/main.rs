// The Borrow Checker :
// The Rust compiler has a borrow checker that compares scopes to determine wheter all borows are
// valid. This example shows the same code as the last one but with annotations showing the
// lifetimes of the variables.
// Main function
fn main() {
    // Annotations of the lifetimes of r and x, named 'a and 'b, respectively
    // Here, we've annotated the lifetime of r with 'a and the life time of x with 'b. As you can
    // see, the inner 'b block is much smaller than the outer 'a lifetime block. At compile time,
    // Rust compares the size of two lifetimes and sees that r has a lifetime of 'a but that it
    // refers to memory with a lifetime of 'b. The program is rejected because
    // 'b is shorter than 'a: the subject of the reference doesn't live as long as the reference.
    // This example fixes the code so it doesn't have a dangling reference and compiles without any
    // errors.
    {
        let x = 5;
        let r = &x;
        println!("r:{}", r);
    } // A valid reference because the data as a longer lifetime than the reference 
    // Here, x has the lifetime 'b, which in this case is larger than 'a. This means r can reference
    // x because Rust knows that the reference in r will always be valid while x is valid.
    // Now that we know where the lifetimes of references are and how Rust analyzes lifetimes to
    // ensure references will alwaus be valid, let's explore generic lifetimes of parameters and
    // return values in the context of functions.
}
