// The Borrow Checker :
// The Rust compiler has a borrow checker that compares scopes to determine wheter all borows are
// valid. This example shows the same code as the last one but with annotations showing the
// lifetimes of the variables.
// Main function
fn main() {
    {
        let r; // -------------+-- 'a
        {
            //
            let x = 5; // -+-- 'b
            //
            r = &x; //
        } // -+
        //
        println!("r:{}", r); //
    } // -------------+
    // Annotations of the lifetimes of r and x, named 'a and 'b, respectively
}
