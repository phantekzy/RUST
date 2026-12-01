// Using Trait Bounds to Conditionally Implement Methods
// By using a trait bound with an impl block that used generic type parameters, we can implement
// methods  conditionally for types that implement the specified traits.
// For example, the type Pair<T> always implements the new function. But Pair<T> only implements the
// cmp_display method if its inner type T implements the PartialOrd trait that enables comparision
// and the Display trait that enables printing.

use std::fmt::Display;

// Pair Struct
struct Pair<T> {
    x: T,
    y: T,
}

// Conditionally implement methods on a generic type depending on trait bounds
//
// We can also conditionally implement a trait for any type that implements another trait.
// Implementations of a trait on any type that satisfies the trait bounds are called blanket
// Implementations and are extensively used in the Rust standard library. For example, the standard
// library implements the ToString trait on any type that implements the Display trait. The impl
// block in the standard library looks similar to this code :
// impl<T: Display> ToString for T {}
// Because the standard library has his blanket Implementation, we can call the to_string method
// defined by the ToString trait on any type that implements the Display trait. For example, we can
// turn integers into their corresponding String values like this because integers implement Display
// let s = 3.to_string();
// Blanket Implementations appear in the documentation for the trait in the "implementors" section.
// Trait and trait bounds let us write code that uses generic type parameters to reduce duplication
// but also specify to the compiler that we want the generic type to have particular behavior.
// The compiler can then use the trait bound information to check that all the concrete types used
// with our code provide the correct behavior. In dynamically typed languages, we would get an error
// at runtime if we called a method on a type that the type didn't implement. But Rust moves these
// errors to compile time so we're forced to fix the problems before our code is even able to run.
// Additionally we don't have to write code that checks for behavior at runtime because we already
// checked at compile time. Doing so improves performance without having to give up the flexibility
// of generics.
// Another kind of generic that we've already been using is called lifetimes. Rather than ensuring
// that a type has the behavior we want, lifetimes ensure that references are valid as long as we
// need them to be.

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x > self.y {
            println!("The largest member is x = {}", self.x);
        } else if self.x < self.y {
            println!("The largest member is y = {}", self.y);
        } else {
            println!("Both members are equal");
        }
    }
}
// Main function
fn main() {
    let int_pair = Pair::new(3, 7);
    let str_pair = Pair::new("a", "b");

    println!("{} and {}", int_pair.x, int_pair.y);

    let p1 = Pair::new(10, 4);
    p1.cmp_display();

    let p2 = Pair::new(3, 9);
    p2.cmp_display();

    let p3 = Pair::new("rust", "rust");
    p3.cmp_display();

    let _p4 = Pair::new(vec![1, 2], vec![3, 4]);
    println!("{} and {}", str_pair.x, str_pair.y);
}
