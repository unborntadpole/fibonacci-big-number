use num_bigint::BigUint;
use num_traits::One;


#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
#[cfg(target_arch = "wasm32")]
pub fn fibonacci_fast_doubling(n: u32) -> String {
    _helper(BigUint::from(n)).0.to_string()
}

#[wasm_bindgen]
#[cfg(target_arch = "wasm32")]
pub fn fibonacci_old(n: u32) -> String {
    fibonacci_old_helper(n).to_string()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn fibonacci_fast_doubling(n: u32) -> BigUint {
    _helper(BigUint::from(n)).0
}

#[allow(dead_code)]
#[cfg(not(target_arch = "wasm32"))]
pub fn fibonacci_old(n: u32) -> BigUint {
    fibonacci_old_helper(n)
}

fn _helper(k: BigUint) -> (BigUint, BigUint) {
    if k == BigUint::ZERO {
        return (BigUint::ZERO, BigUint::one());
    }
    let (f_k, f_k_plus_1) = _helper(&k / 2u32);

    let f_2k = BigUint::one() * &f_k * ((&f_k_plus_1 * 2u32) - &f_k);
    let f_2k_plus_1 = BigUint::one() * &f_k * &f_k + &f_k_plus_1 * &f_k_plus_1;
    if k % 2u32 == BigUint::ZERO {
        return (f_2k, f_2k_plus_1)
    } else {
        return (f_2k_plus_1.clone(), f_2k + f_2k_plus_1)
    }
}

#[allow(dead_code)]
fn fibonacci_old_helper(n: u32) -> BigUint {
    let mut x1: BigUint = BigUint::one();
    let mut x2: BigUint = BigUint::one();
    for _i in 1..n{
        let x3: BigUint = x1 + &x2;
        x1 = x2;
        x2 = x3;
    }
    x1
}


#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn small_numbers(){
        let (a,b,c)= (3u32,5u32,8u32);
        assert_eq!(BigUint::from(a),fibonacci_fast_doubling(4));
        assert_eq!(BigUint::from(b),fibonacci_fast_doubling(5));
        assert_eq!(BigUint::from(c),fibonacci_fast_doubling(6));
    }

    #[test] // run this test with argument: -- --show-output
    fn bench_fib(){
        use std::time::{Instant,Duration};

        let nums:Vec<u32> = vec![200_000, 1_000_000, 2_000_000, 10_000_000];
        for num in nums{
            let start: Instant = Instant::now();
            let _ = fibonacci_fast_doubling(num);
            let duration: Duration = start.elapsed();
            println!("Time for {} is: {:?}", num, duration);
        }
    }

    #[test]
    fn fib_old(){
        assert_eq!(BigUint::from(8 as u32),fibonacci_old(6));
    }
}