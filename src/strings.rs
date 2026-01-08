// Primitive: Immutable fixed-length string
// String = Growable heap-allocated data structure

pub fn run() {
    // Basic string
    let x = "Hello, world!";
    println!("{}", x);

    // String with interpolation
    let name = "Alice";
    let age = 25;
    println!("{} is {} years old", name, age);

    // String with format
    let name = String::from("Alice");
    let age = 25;
    println!("{} is {} years old", name, age);

    let mut message = String::from("Hello");
    message.push_str(",");
    message.push_str(" world!");
    println!("{}", message);

    // Capacity in bytes
    println!("Capacity: {}", message.capacity());

    // Check if empty
    println!("Is empty: {}", message.is_empty());
    
    // Contains
    println!("Contains 'world': {}", message.contains("world"));
    
    // Replace --> It's not in-place, it returns a new string
    println!("Replace 'world' with 'Rust': {}", message.replace("world", "Rust"));
    
    // Split --> Splits the string into an iterator of substrings
    for word in message.split_whitespace() {
        println!("{}", word);
    }

    // Assert
    assert!(message.contains("world")); // True condition, silently passes
    assert!(message.contains("Rust")); // False condition, panics
    assert_eq!(message, "Hello, Rust!"); // True condition, silently passes
    assert_ne!(message, "Hello, world!"); // False condition, panics
}   