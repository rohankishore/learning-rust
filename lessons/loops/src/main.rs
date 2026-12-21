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

    let mut n:i32 = 10;

    while n != 0 {
        println!("{}", n);
        n -= 1; 
        // prints from 10 to 1
    }

    // ranges 

    for n in 1..3{
        println!("{}", n);
    };
}
