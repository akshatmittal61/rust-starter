pub fn run() {
    // Print to console
    println!("Hello World");

    // Basic formatting
    println!("{}, {}, {}", "Hello", "world", 1);
    println!("{} days", 21);

    // Positional arguments
    println!("{0}, {1}. {1}, {0}", "Alice", "Bob");

    // Named arguments
    println!("Base10: {}, Base2: {}, Base8: {}, Base16: {}", 10, 10, 10, 10);
    println!("{} of {:b} people know binary, the other half don't", 1, 2);
    println!(
        "{name} loves to {activity}",
        name = "Alice",
        activity = "play basketball"
    );

    // Right-align
    println!("{number:>width$}", number = 1, width = 6);
    println!("{:.*}", 2, 1.23456789);

    // Debug trait
    println!("{:?}", ("Alice", "Bob", 1, true));
    println!("{:?}", "Alice");
}