use core::arch::asm;

use crate::config::*;
use crate::task::TaskContext;
use crate::trap::TrapContext;

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct KernelStack {
    data: [u8; KERNEL_STACK_SIZE],
}

#[repr(align(4096))]
#[derive(Copy, Clone)]
struct UserStack {
    data: [u8; USER_STACK_SIZE],
}

static KERNEL_STACK: [KernelStack; MAX_APP_NUM] = [
    KernelStack {
        data: [0; KERNEL_STACK_SIZE],
    };
    MAX_APP_NUM
];

static USER_STACK: [UserStack; MAX_APP_NUM] = [
    UserStack {
        data: [0; USER_STACK_SIZE],
    };
    MAX_APP_NUM
];

impl KernelStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + KERNEL_STACK_SIZE
    }

    pub fn push_context(
        &self,
        trap_cx: TrapContext,
        task_cx: TaskContext,
    ) -> &'static mut TaskContext {
        unsafe {
            let trap_cx_ptr = (
                self.get_sp() - core::mem::size_of::<TrapContext>()
            ) as *mut TrapContext;

            trap_cx_ptr.write(trap_cx);

            let task_cx_ptr = (
                trap_cx_ptr as usize - core::mem::size_of::<TaskContext>()
            ) as *mut TaskContext;

            task_cx_ptr.write(task_cx);

            &mut *task_cx_ptr
        }
    }
}

impl UserStack {
    fn get_sp(&self) -> usize {
        self.data.as_ptr() as usize + USER_STACK_SIZE
    }
}

fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

unsafe extern "C" {
    fn _num_app();
}

pub fn get_num_app() -> usize {
    let num_app_ptr = _num_app as *const () as *const usize;

    unsafe {
        num_app_ptr.read_volatile()
    }
}

pub fn load_apps() {
    let num_app_ptr = _num_app as *const () as *const usize;

    let num_app = get_num_app();

    if num_app == 0 || num_app > MAX_APP_NUM {
        panic!("Invalid application number: {}", num_app);
    }

    let app_start = unsafe {
        core::slice::from_raw_parts(
            num_app_ptr.add(1),
            num_app + 1
        )
    };

    for i in 0..num_app {
        let base_i = get_base_i(i);

        let app_len = app_start[i + 1] - app_start[i];

        if app_len > APP_SIZE_LIMIT {
            panic!("Application {} is too large!", i);
        }

        println!(
            "[kernel] Loading app_{} to {:#x}",
            i,
            base_i
        );

        // Clear application memory
        for addr in base_i..base_i + APP_SIZE_LIMIT {
            unsafe {
                (addr as *mut u8).write_volatile(0);
            }
        }

        // Get application binary data
        let src = unsafe {
            core::slice::from_raw_parts(
                app_start[i] as *const u8,
                app_len
            )
        };

        // Get destination memory
        let dst = unsafe {
            core::slice::from_raw_parts_mut(
                base_i as *mut u8,
                app_len
            )
        };

        dst.copy_from_slice(src);
    }

    // Synchronize instruction fetch after loading applications
    unsafe {
        asm!("fence.i");
    }
}

pub fn init_app_cx(app_id: usize) -> &'static TaskContext {
    KERNEL_STACK[app_id].push_context(
        TrapContext::app_init_context(
            get_base_i(app_id),
            USER_STACK[app_id].get_sp()
        ),
        TaskContext::goto_restore()
    )
}
