#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{get_time, yield_};

#[no_mangle]
fn main() -> i32 {
    println!("Test 04yield_fib start, time = {}", get_time());

    let mut a: usize = 0;
    let mut b: usize = 1;

    for i in 0..10 {
        let c = a + b;
        a = b;
        b = c;
        println!("04yield_fib: fib[{}] = {}, time = {}", i + 2, c, get_time());
        yield_();
    }

    let mut checksum: usize = 0;
    for i in 0..20000 {
        checksum = (checksum + i) % 1000003;
        if i % 5000 == 0 {
            println!("04yield_fib: checksum step {}, value = {}", i, checksum);
            yield_();
        }
    }

    println!("04yield_fib: final checksum = {}", checksum);
    println!("Test 04yield_fib OK!");
    0
}
