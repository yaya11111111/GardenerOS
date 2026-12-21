use alloc::vec::Vec;
use lazy_static::lazy_static;

use crate::sync::UPSafeCell;

use crate::mm::{
    KERNEL_SPACE,
    MapPermission,
    VirtAddr,
};

use crate::config::kernel_stack_position;

pub struct PidHandle(pub usize);

struct PidAllocator {
    current: usize,
    recycled: Vec<usize>,
}

impl PidAllocator {
    pub fn new() -> Self {
        Self {
            current: 0,
            recycled: Vec::new(),
        }
    }

    pub fn alloc(&mut self) -> PidHandle {
        if let Some(pid) = self.recycled.pop() {
            PidHandle(pid)
        } else {
            self.current += 1;

            PidHandle(self.current - 1)
        }
    }

    pub fn dealloc(&mut self, pid: usize) {
        assert!(pid < self.current);

        assert!(
            !self.recycled.contains(&pid),
            "pid {} has been deallocated!",
            pid
        );

        self.recycled.push(pid);
    }
}

lazy_static! {
    static ref PID_ALLOCATOR: UPSafeCell<PidAllocator> =
        unsafe {
            UPSafeCell::new(PidAllocator::new())
        };
}

pub fn pid_alloc() -> PidHandle {
    PID_ALLOCATOR.exclusive_access().alloc()
}

impl Drop for PidHandle {
    fn drop(&mut self) {
        PID_ALLOCATOR
            .exclusive_access()
            .dealloc(self.0);
    }
}

pub struct KernelStack {
    pid: usize,
}

impl KernelStack {
    pub fn new(pid_handle: &PidHandle) -> Self {
        let pid = pid_handle.0;

        let (bottom, top) =
            kernel_stack_position(pid);

        KERNEL_SPACE
            .exclusive_access()
            .insert_framed_area(
                bottom.into(),
                top.into(),
                MapPermission::R | MapPermission::W,
            );

        Self { pid }
    }

    #[allow(unused)]
    pub unsafe fn push_on_top<T>(
        &self,
        value: T
    ) -> *mut T {
        let (bottom, top) =
            kernel_stack_position(self.pid);

        let addr = top
            .checked_sub(core::mem::size_of::<T>())
            .unwrap()
            & !(core::mem::align_of::<T>() - 1);

        assert!(addr >= bottom);

        let ptr = addr as *mut T;

        unsafe {
            ptr.write(value);
        }

        ptr
    }

    pub fn get_top(&self) -> usize {
        let (_, top) =
            kernel_stack_position(self.pid);

        top
    }
}

impl Drop for KernelStack {
    fn drop(&mut self) {
        let (bottom, _) =
            kernel_stack_position(self.pid);

        let bottom_va: VirtAddr = bottom.into();

        KERNEL_SPACE
            .exclusive_access()
            .remove_area_with_start_vpn(
                bottom_va.into()
            );
    }
}
