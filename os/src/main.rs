#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

use core::arch::global_asm;

extern crate alloc;
#[macro_use]
extern crate bitflags;

#[macro_use]
mod console;

mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod loader;
mod config;
mod task;
mod timer;
mod mm;
mod sync;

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
    mm::init();
    trap::init();
    loader::load_apps();
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    task::run_first_task();

    panic!("Unreachable in rust_main!");
}
