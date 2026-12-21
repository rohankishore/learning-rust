fn main() {

    // for loop
    let mut counter : i32 = 0;
    let result:i32 = loop {

        counter += 1;

        if counter == 5 {
            break counter * 2;
        }
    };

    println!("Result: {}", result); // ans will be 5*2 = 10


    // while loop
}
