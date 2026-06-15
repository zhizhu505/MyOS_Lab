mod heap_allocator;
mod address;
mod page_table;
mod frame_allocator;
mod memory_set;

pub use address::{
    PhysAddr, PhysPageNum, StepByOne, VirtAddr, VirtPageNum, VPNRange,
};

pub use page_table::{
    PageTable,
    PageTableEntry,
    PTEFlags,
    translated_byte_buffer,
    translated_str,
    translated_refmut,
};

pub use frame_allocator::{
    frame_alloc,
    FrameTracker,
};

pub use memory_set::{
    remap_test,
    KERNEL_SPACE,
    MapPermission,
    MemorySet,
};

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();

    KERNEL_SPACE.exclusive_access().activate();
}
