mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use alloc::sync::Arc;

use lazy_static::lazy_static;

use crate::loader::get_app_data_by_name;

pub use context::TaskContext;

pub use manager::add_task;

use manager::fetch_task;

use pid::{
    KernelStack,
    PidHandle,
    pid_alloc,
};

pub use processor::{
    current_task,
    current_trap_cx,
    current_user_token,
    run_tasks,
};

use processor::{
    schedule,
    take_current_task,
};

use switch::__switch;

use task::{
    TaskControlBlock,
    TaskStatus,
};

lazy_static! {
    pub static ref INITPROC: Arc<TaskControlBlock> =
        Arc::new(
            TaskControlBlock::new(
                get_app_data_by_name("initproc")
                    .unwrap()
            )
        );
}

pub fn add_initproc() {
    add_task(INITPROC.clone());
}

pub fn suspend_current_and_run_next() {
    let task = take_current_task().unwrap();

    let mut task_inner =
        task.inner_exclusive_access();

    let task_cx_ptr =
        &mut task_inner.task_cx as *mut TaskContext;

    task_inner.task_status = TaskStatus::Ready;

    drop(task_inner);

    add_task(task);

    schedule(task_cx_ptr);
}

pub fn exit_current_and_run_next(
    exit_code: i32
) -> ! {
    let task =
        take_current_task().unwrap();

    assert!(
        !Arc::ptr_eq(&task, &INITPROC),
        "initproc exited: {}",
        exit_code
    );

    let mut inner =
        task.inner_exclusive_access();

    inner.task_status = TaskStatus::Zombie;

    inner.exit_code = exit_code;

    {
        let mut initproc_inner =
            INITPROC.inner_exclusive_access();

        for child in inner.children.iter() {
            child
                .inner_exclusive_access()
                .parent = Some(
                    Arc::downgrade(&INITPROC)
                );

            initproc_inner.children.push(
                child.clone()
            );
        }
    }

    inner.children.clear();

    inner.memory_set.recycle_data_pages();

    drop(inner);

    drop(task);

    let mut unused =
        TaskContext::zero_init();

    schedule(&mut unused as *mut _);

    unreachable!(
        "A zombie process must not be scheduled again"
    );
}
