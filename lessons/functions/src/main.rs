fn main() {
    hello("Rohan"); // or hello(name: "Rohan")
    add(30,39); // 30 + 39 = 69 (nice)
    is_even(32); // 32 is even
}

fn hello(name: &str){
    println!("Hello {} \n", name);
}

fn add(a: i32, b: i32){
    println!("{} + {} = {} \n", a, b, (a+b));
}

fn is_even(num : i32){

    if num % 2 == 0 {
        println!("{} is even", num);
    }

    else {
        println!("{} is odd", num);
    }
}