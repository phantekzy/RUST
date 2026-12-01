// Using Trait Bounds to Conditionally Implement Methods
// By using a trait bound with an impl block that used generic type parameters, we can implement
// methods  conditionally for types that implement the specified traits.
// For example, the type Pair<T> always implements the new function. But Pair<T> only implements the
// cmp_display method if its inner type T implements the PartialOrd trait that enables comparision
// and the Display trait that enables printing.

// Pair Struct
struct Pair<T> {
    x: T,
    y: T,
}
// Main function
fn main() {}
