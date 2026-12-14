mod heap_allocator;
mod address;
mod page_table;
mod frame_allocator;

use address::{VPNRange, StepByOne};

pub use address::{
    PhysAddr,
    VirtAddr,
    PhysPageNum,
    VirtPageNum,
};

use page_table::PTEFlags;

pub use page_table::PageTableEntry;

pub use frame_allocator::{
    FrameTracker,
    frame_alloc,
};

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();

    frame_allocator::init_frame_allocator();
    frame_allocator::frame_allocator_test();
}