#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Hello! This is my own application in Experiment 3.");

    let a: usize = 123;
    let b: usize = 456;

    println!("{} + {} = {}", a, b, a + b);
    println!("My application finished successfully!");

    0
}
