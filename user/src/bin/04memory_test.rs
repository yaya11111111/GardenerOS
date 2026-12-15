#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

#[unsafe(no_mangle)]
fn main() -> i32 {
    println!("Lab6 memory management test started!");

    let values: [usize; 5] = [10, 20, 30, 40, 50];

    let sum: usize = values.iter().sum();

    println!("Array sum = {}", sum);

    println!("Lab6 memory management test finished!");

    0
}
