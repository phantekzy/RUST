// Fixing the largest function with trait bounds
// Now that we know how to specify the behavior we want to use using the generic type parameter's
// bound, let's see a past example we had.
// In the body of largest, we wanted to compare two values of type T using the greater than
// operator. Because that operator is defined as a default method on the standard library trait
// std::cmp::PartialOrd, We need to specify PartialOrd in the trait bounds for T so the largest
// function can work on slices of any type that we can compare.
//
// Main function
fn main() {}
