pub fn run() {
    let person: (&str, i8, f64) = ("Akshat", 25, 1.75);
    println!("{} is {} years old and {} feet tall", person.0, person.1, person.2);
}