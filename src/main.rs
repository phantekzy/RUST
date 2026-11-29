// Fixing the largest function with trait bounds
// Now that we know how to specify the behavior we want to use using the generic type parameter's
// bound, let's see a past example we had.
// In the body of largest, we wanted to compare two values of type T using the greater than
// operator. Because that operator is defined as a default method on the standard library trait
// std::cmp::PartialOrd, We need to specify PartialOrd in the trait bounds for T so the largest
// function can work on slices of any type that we can compare. We don't need to bring PartialOrd into
// scope because it's in the prelude.
// This time when we compile the code, we get a different set of errors :
fn largest<T: PartialOrd>(list: &[T]) -> T {
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest {
            largest = item;
        }
    }
    largest
} // The key line in this error is cannot move out of type[T], a non-copy slice. with our
// non-generic version of the largest function, we were only trying to find the largest i32 or
// char. As discussed in "Stack-only Data: Copy", types like i32 and char that have a known size can
// be stored on the stack, so they implement the copy trait. But when we made the largest function
// generic, it became possible for the list parameter to have types in it that don't implement the
// Copy trait. Consequently, we wouldn't be able to move the value out of list[0] and into the
// largest variable, resulting in this error.
// To call this code with only those types that implement the Copy trait, we can add copy to the
// trait bounds of T! like this

// Main function
fn main() {
    let list = [1, 2, 3, 4, 5];
    let order = largest(&list);
    println!("Largest: {order}");
}
