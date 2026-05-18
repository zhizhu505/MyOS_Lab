#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[no_mangle]
fn main() -> i32 {
    let mut a = 0;
    let mut b = 1;
    println!("Fibonacci Sequence:");
    for _ in 0..10 {
        println!("{}", a);
        let next = a + b;
        a = b;
        b = next;
    }
    println!("Test fibonacci OK!");
    0
}
