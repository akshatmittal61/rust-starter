pub fn run() {
    // Variables are immutable by default
    let name = "Akshat";
    println!("Name: {}", name);

    // name = "Alice"; <-- Error: cannot assign twice to immutable variable `name`

    // Shadowing
    let name = "Akshat Mittal";
    println!("Name: {}", name);

    // Mutability
    let mut age = 25;
    println!("Age: {}", age);

    age = 26;
    println!("Age: {}", age);

    // multiple vars
    let (name, age) = ("Akshat", 25);
    println!("Name: {}, Age: {}", name, age);
}