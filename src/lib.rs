use std::fmt::Display;

// Returning Types that implement Traits
// We can also use the impl Trait syntax in the return position to return a value of some type that
// implements a trait, as shown here :
// The ability to return a type that is only specified by the trait it implements is especially
// useful in the context of closures and iterators, which we cover soon. Closures and iterators
// create types that only the compiler knows or types that are very long to specify. The impl
// Trait syntax lets you concisely specify that a function returns some type that implements the
// iterator trait without needing to write out a very long type.
// However, we can only use impl Trait if we're returning a single type.
// For example, this code that returns either a NewsArticle or a Tweet with the return type
// specifed as impl Summary wouldn't work :
fn returns_summarizable(switch: bool) -> impl Summary {
    if switch {
        NewsArticle {
            headline: String::from("test"),
            location: String::from("test"),
            author: String::from("test"),
            content: String::from("test"),
        }
    } else {
        Tweet {
            username: String::from("test"),
            content: String::from("test"),
            reply: false,
            retweet: true,
        }
    }
    // Returning eiter a NewsArticle or a Tweet isn't allowed due to restrictions around how the
    // impl Trait syntax is implemented in the compiler. We will cover how to write a function with
    // this behavior later.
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
