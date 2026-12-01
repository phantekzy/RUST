// Fixing the largest function with trait bounds
// Now that we know how to specify the behavior we want to use using the generic type parameter's
// bound, let's return to an example we hadf to fix the definition of the largest function that uses
// a generic type parameter! last time we tried to run that code we had an error
// ERROR : NOTE : an implementation of std::cmp:PartialOrd might be missing for T
// Main function
fn main() {
    let list = [1, 2, 3, 4, 5];
    let order = largest(&list);
    println!("Largest: {order}");
}
