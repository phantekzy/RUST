// Fixing the largest function with trait bounds
// Now that we know how to specify the behavior we want to use using the generic type parameter's
// bound, let's return to an example we hadf to fix the definition of the largest function that uses
// a generic type parameter! last time we tried to run that code we had an error
// ERROR : NOTE : an implementation of std::cmp:PartialOrd might be missing for T
// In the body of largerst, we wanted to compare two values of type T using the greater than >
// operator. Because that operator is defined as default method on the standard library trait
// std::cmp::PartialOrd, we need to specify PartialOrd in the trait bounds for T so the largest
// function can work on slices of any type that we can compare. We don't need to bring PartialOrd
// into scope Because it's in the prelude.
// let's change the signature of largest to look like this :

// If we compile we will get a different error !
// 1. cannot move out of type `[T]`, a non-copy slice
// The key line in this error is cannot move out of type [T], a non-copy slice.
// With our non generic versions of the largest function, we were only trying to find the largest
// i32 or char. As discused before , types like i32 and char that have a known size can be stored on
// the stack, so they implement the Copy trait. But when we made the largest function generic, it
// became possible for the list parameter to have types in it that don't implement the Copy trait.
// Conseauently, we wouldn't be able to move the value out of the list[0] and into the largest
// variable , resulting in this error.
// To call this code with only those types that implement the Copy trait, we can add Copy to the
// trait bounds of T!
// Ths code shows the complete code of a generic largest function that will compile as long the
// types of the values in the slice that we pass into the function implement the PartialOrd and Copy
// trais , as i32 and char do.
// A working definition of the largest function that works on any generic type that implements the
// PartialOrd and Copy traits
// If we don't want to restrict the largest function to the types that implement the Copy trait, we
// could specify that T has the trait bound Clond instead of Copy. Then we could clone each value in
// the slice when we want the largest function to have ownership. Using the clone function means
// we're potentially making more heap allocation in the case of types tjat own heal data like
// String, and heap allocations can be slow if we're working with large amounts of data.
// Another way we could implement largest is for the function to return a reference to a T value in
// the slice . if we change the return type into &T instead of T, thereby changing the body of the
// function to return a reference, we wouldn't need the Clone or copy trait bounds and we could
// avoid heap allocations
fn largest<T: PartialOrd + Clone>(list: &[T]) -> T {
    let mut largest = list[0].clone();
    for item in list {
        if item > &largest {
            largest = item.clone();
        }
    }
    largest
}
//
//
// Main function
fn main() {
    let numbers = vec![34, 50, 25, 100, 65];
    println!("Largest number: {}", largest(&numbers));

    let chars = vec!['y', 'm', 'a', 'q'];
    println!("Largest char: {}", largest(&chars));
}
