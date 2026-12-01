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
fn largest<T: PartialOrd>(list: &[T]) {}
// Main function
fn main() {
    let list = [1, 2, 3, 4, 5];
    let order = largest(&list);
    println!("Largest: {order}");
}
