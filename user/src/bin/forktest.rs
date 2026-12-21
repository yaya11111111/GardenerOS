#![no_std]
#![no_main]

#[macro_use]
extern crate user_lib;

use user_lib::{fork, getpid, waitpid};

#[unsafe(no_mangle)]
fn main() -> i32 {
    let parent = getpid();

    println!("forktest started!");

    let pid = fork();

    if pid < 0 {
        println!("fork failed!");
        return 1;
    }

    if pid == 0 {
        let child = getpid();

        println!(
            "child pid={}, parent pid={}",
            child,
            parent
        );

        if child == parent || child < 0 {
            return 1;
        }

        return 42;
    }

    let mut code = 0;

    let reaped = waitpid(
        pid as usize,
        &mut code
    );

    println!(
        "parent pid={}, waited pid={}, exit_code={}",
        parent,
        reaped,
        code
    );

    if reaped != pid || code != 42 {
        println!("forktest failed!");
        return 1;
    }

    if waitpid(pid as usize, &mut code) != -1 {
        println!("Child was not reaped!");
        return 1;
    }

    println!("forktest passed!");

    0
}
