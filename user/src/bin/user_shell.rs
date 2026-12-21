#![no_std]
#![no_main]

extern crate alloc;

#[macro_use]
extern crate user_lib;

use alloc::string::String;
use user_lib::{fork, exec, waitpid};
use user_lib::console::getchar;

const LF: u8 = 0x0a;
const CR: u8 = 0x0d;
const DL: u8 = 0x7f;
const BS: u8 = 0x08;

#[unsafe(no_mangle)]
pub fn main() -> i32 {
    println!("Rust user shell");

    let mut line = String::new();

    print!(">> ");

    loop {
        let c = getchar();

        match c {
            LF | CR => {
                println!("");

                if !line.is_empty() {
                    line.push('\0');

                    let pid = fork();

                    if pid < 0 {
                        println!("Fork failed!");
                    } else if pid == 0 {
                        if exec(line.as_str()) == -1 {
                            println!("Error when executing!");
                            return -4;
                        }

                        unreachable!();
                    } else {
                        let mut exit_code: i32 = 0;

                        let exit_pid = waitpid(
                            pid as usize,
                            &mut exit_code
                        );

                        assert_eq!(pid, exit_pid);

                        println!(
                            "Shell: Process {} exited with code {}",
                            pid,
                            exit_code
                        );
                    }

                    line.clear();
                }

                print!(">> ");
            }

            BS | DL => {
                if !line.is_empty() {
                    print!("{}", BS as char);
                    print!(" ");
                    print!("{}", BS as char);
                    line.pop();
                }
            }

            _ => {
                print!("{}", c as char);
                line.push(c as char);
            }
        }
    }
}
