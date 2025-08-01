use std::io;
use num_bigint::BigUint;
use num_traits::One;

fn main() {
    println!("Enter the value of n: (Series starts with 0. If you want to start with 1, increase the value of n by 1!)");
    let mut n = String::new();
    io::stdin().read_line(&mut n).expect("Input failed");
    let n: u32 = n.trim().parse().expect("Enter valid interger");
    let mut x1: BigUint = BigUint::ZERO;
    let mut x2: BigUint = BigUint::one();
    print!("All fibonacci numbers before nth: ");
    for i in 1..n{
        print!("{x1}{}", if i < n-1 {", "} else {"\n"});
        let x3: BigUint = x1 + &x2;
        x1 = x2;
        x2 = x3;
    }
    print!("{}", if n == 1 {"\n"} else {""});
    println!("(Series started with 0 as the 1st number)");
    println!("{n}th fibonacci number is: {x1}");
}
