//! Fresh-consumer canary: use the public API as a new dependant would.

fn main() {
    assert_eq!(
        murder::greet(),
        "Hello from murder!",
        "the library must return its greeting"
    );
}
