fn main() {
    let x = 10;
    println!("{}", x); // we need a string literal (like in C, but with curly bracks)

    let y = 15;
    println!("{}", (x+y)); // try adding x and y

    let mut z = 10; // mutable vars
    z = 11;
    println!("{}", z); // z is now 11

    let a = "hello,";
    let b = "rohan!";
    println!("{}", format!("{} {}", a, b));
}

/*
Output till now:
10
25
11
*/

/*
Few Notes about mutability

1. Immutable Variables (Default)
   - Variables declared using `let` are immutable by default.
   - Their values cannot be changed after initialization.

   Example:
       let x = 10;
       x = 20; // ERROR: cannot assign twice to immutable variable.

2. Mutable Variables (`mut`)
   - Use the `mut` keyword to make a variable mutable.
   - Mutable variables allow their values to be changed.

   Example:
       let mut x = 10;
       x = 20; // Valid.

3. Mutability and Data Types
   - `mut` allows changing a variable's value, not its data type.
   - Rust is statically typed.

   Example:
       let mut x = 10;
       x = 20;       // Valid.
       x = "hello";  // ERROR: mismatched types.

4. Constants (`const`)
   - Constants are always immutable.
   - They must have an explicit type annotation.
   - Their values must be known at compile time.

   Example:
       const PI: f64 = 3.14159;

5. Variable Shadowing
   - Shadowing allows declaring a new variable with the same name.
   - Use `let` again to shadow an existing variable.
   - Shadowing can also change the variable's data type.

   Example:
       let x = 10;
       let x = x + 5;
       let x = "hello"; // Valid.

IMPORTANT:
   let x = 10;       // Immutable variable.
   let mut x = 10;   // Mutable variable.
   const X: i32 = 10; // Constant.
*/