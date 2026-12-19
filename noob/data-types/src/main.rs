fn main() {

    // Scalar Data Types

    let x : u32 = 25; // unsigned. cant be negative
    let y : i32 = -27; //signed. this is the default for nums in Rust.

    println!("{}", x);
    println!("{}", y);

    /*
    output:
        25
        -27
     */

    let a : f64 = 545.51; // 64 bit floating point

    let is_active: bool = true; // boolean

    let grade: char = 'A'; // single char. >1 character = Error! USE SINGLE QUOTES

    println!("a: {}, is_active: {}, grade: {}", a, is_active, grade);

    /*
    OUTPUT:
    a: 545.51, is_active: true, grade: A
     */


     // Compount Data Types

     //tuple
     let person : (&str, u32) = ("Rohan", 20);
     println!("{} is {} years old", person.0, person.1); //ik, so weird!

     // arrays
     let weights : [i32; 5] = [56, 55, 53, 57, 52];
     println!("First weight is {}kg", weights[0]);
}
