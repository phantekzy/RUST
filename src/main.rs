// Generic Lifetimes in Functions
// More Examples about Lifetimes :
// Lifetimes in Rust track how long a reference remails valid so the compiler can prevent dangling
// pointers. Most of the time, Rust infers them automatically, so we can only write explicit
// lifetime annotations 'a when multiple references interact and the relationship needs to be clear.
//
// Here four pratical examples showing when lifetimes come and howw they work :
// 1. Struct holding a reference :
// If a struct stores a borrowed reference (&str or &i32) instead of owning the data (String or
// i32),  it must declare a lifetime parameter, that tells Rust the struct instace cannot outlive
// the data behinf the reference.
struct Excerpt<'a> {
    part: &'a str,
}
// 2. Dangling References Caught at compiler Time :
// Lifetimes stop us from returning a reference to local data that gets destroyed at the end of a
// function.
fn dangling() -> &str {
    let s = String::from("temporary");
    s.as_str()
} // Fails to compile: 's' is dropped when "dangling()" ends
// Because 's' is owned inside dangling(), its memory is freed when the function returns.
// Handing out &str pointing to s would leave a dangling reference . To return owneda text instead,
// return String (Moving ownership out).

// 3. Single Reference Input (Lifetime Elision) :
fn first_word(s: &str) -> &str {
    match s.find(' ') {
        Some(index) => &s[..index],
        None => s,
    }
}

// Main function
fn main() {
    let novel = String::from("Call me Lotfi . Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let excerpt = Excerpt {
        part: first_sentence,
    };
    println!("Excerpt: {}", excerpt.part)
    // If we tried to use excerpt after novel was dropped or moved, the compiler would block it
    // because excerpt.part points into novel's memory.
}
