// Validating References with Lifetimes
// One detail we didn't discuss in "References and Borrowing" is that every reference in Rust has a
// lifetime, which is the scope for which that reference is valid. Most of the time, lifetimes are
// implicit and inferred, just like most of the time, types are inferred. We must annotate lifetimes
// when the lifetimes of References could be related in a few different ways.
// Rust requires us to annotate the relationships using generic lifetime parameter to ensure the
// actual references used at runtime will definitely be valid.
// The concept of lifetimes is somewhat different from tools in other programming languages,
// arguably making lifetimes Rust's most distinctive feature. Although we won't cover lifetimes in
// their entirety, we will discuss common ways we might encounter lifetimes syntax so we can becom
// familliar with the concepts.
//
// Preventing Dangling References with Lifetimes
// The main aim of lifetimes is to prevent Dangling references, which cause a program to reference
// data other than the data it's intended to reference. Consider this program, which has an outer
// scope and an inner scope :
//{
//   let r;
//}
//   let x = 5;
//   r = &x;
//}
//   println!("r: {}",r);
// An attempt to use a reference whose value has gone out of scope
// NOTE The examples declare variables without givinf them an initial value, so the variable name
// exists in the outer scope. At first glance, this might appear to be in conflict with Rust's
// having no null values. However, if we try to use a variable before giving it a value , we'll get
// a compile-time error, which shows tht Rust ineed does not allo null values.
//
// Main function
fn main() {
    {
        let a;
        {
            let x = 5;
            r = &x;
        }
        println!("r:{}", r);
    }
    // The outer scope declares a variable named r with no initial value, and the inner scope declares a
    // variable named x with the initial value of 5. inside the inner scope, we attempt to set the value
    // of r as a reference to x.. Then the inner scope ends, and we attempt to print the value in r.
    // This code won't compile because the value r is referring to has gone out of scope before we try
    // to use it.
    // NOTE : 'x' does not live long enough
    // The variable x doesn't live long enough . The reason is that x will be out of scope when the
    // inner scope ends. but r is still valid for the outer scope; because its scope is larger, we
    // say that it "lives longer." If rust allowed this code to work, r would be referencing memory
    // that was deallocated when x went out of scope, and anything we tried to do with r wouldn't
    // work correctly. So how does Rust determine that this code is invalid ? it uses a borrow
    // checker.
}
