#![no_std]
#![no_main]

use core::arch::global_asm;

#[macro_use]
mod console;

mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod loader;
mod config;
mod task;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("link_app.S"));

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }

    let sbss_ptr = sbss as *const () as usize;
    let ebss_ptr = ebss as *const () as usize;

    (sbss_ptr..ebss_ptr).for_each(|a| unsafe {
        (a as *mut u8).write_volatile(0)
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn rust_main() -> ! {

    clear_bss();

    println!("[kernel] Hello, world!");

    // Initialize Trap handling
    trap::init();

    // Load all applications
    loader::load_apps();

    // Run the first task
    task::run_first_task();

    panic!("Unreachable in rust_main!");
}
