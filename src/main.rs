use std::io;

fn main() {
    println!("Enter the value of n: (Series starts with 1)");
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Input failed");
    let n: u32 = n.trim().parse().expect("Enter valid interger");
    
    let result = fibonacci::fibonacci_fast_doubling(n);

    println!("(Series started with 1 as the 1st number)");
    println!("nth fibonacci number is: {result}");
}