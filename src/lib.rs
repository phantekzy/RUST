use std::fmt::Display;

// Returning Types that implement Traits
// We can also use the impl Trait syntax in the return position to return a value of some type that
// implements a trait, as shown here :
fn _returns_summarizable() -> impl Summary {
    Tweet {
        username: String::from("Phantekzy"),
        content: String::from("How to code in Rust"),
        reply: false,
        retweet: true,
    } // By using impl Summary for the return type, we specify that the _returns_summarizable
    // function returns some type that implements the Summary trait without naming the concrete
    // type. In this case, _returns_summarizable returns a Tweet, but the code calling this function
    // doen't know that.
    // The ability to return a type that is only specified by the trait it implements is especially
    // useful in the context of closures and iterators, which we cover soon. Closures and iterators
    // create types that only the compiler knows or types that are very long to specify. The impl
    // Trait syntax lets you concisely specify that a function returns some type that implements the
    // iterator trait without needing to write out a very long type.
    // However, we can only use impl Trait if we're returning a single type.
    // For example, this code that returns either a NewsArticle or a Tweet with the return type
    // specifed as impl Summary wouldn't work :
}
pub trait Summary {
    fn summarize_author(&self) -> String;
    fn summarize(&self) -> String {
        format!("Read more {}...", self.summarize_author())
    }
}
pub fn notify<T: Summary + Display>(_item: T) {}
pub struct Tweet {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub retweet: bool,
}

impl Summary for Tweet {
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}
// NewsArticle Struct :
pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}
