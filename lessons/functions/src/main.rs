fn main() {
    hello("Rohan"); // or hello(name: "Rohan")
    add(30,39) // 30 + 39 = 69 (nice)
}

fn hello(name: &str){
    print!("Hello {} \n", name);
}

fn add(a: i32, b: i32){
    print!("{} + {} = {} \n", a, b, (a+b));
}