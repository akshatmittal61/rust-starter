/*
Primitive types:
    Integers: u8, i8, u16, i16, u32, i32, u64, i64, u128, i128
    Floats: f32, f64
    Boolean: bool
    Character: char
    Tuple: (type1, type2, ...)
    Array: [type; size]

    Also, Rust is a statically typed language, but the compiler can usually infer the type of a variable.
    You can also use the `:` operator to explicitly declare the type of a variable.
    For example:
    let x: i32 = 5;

    However, compiler usually infers the type of a variable based on the value assigned to it.
 */

pub fn run() {
    // Integers
    let x = 5;
    let y = 10;
    println!("{} + {} = {}", x, y, x + y);

    // Floats
    let x = 5.5;
    let y = 10.5;
    println!("{} + {} = {}", x, y, x + y);

    // Find max size
    println!("Max size of i32: {}", std::i32::MAX);
    println!("Max size of i64: {}", std::i64::MAX);

    // Boolean
    let x = true;
    let y = false;
    println!("{:?}", (x, y));

    // Character
    let x = 'a';
    let y = 'b';
    let face = '\u{1F600}';
    println!("{:?}", (x, y, face));
}