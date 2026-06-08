mod heap_allocator;
mod address;
mod page_table;
mod frame_allocator;
mod memory_set;

use alloc::vec::Vec;

pub use address::{
    PhysAddr, PhysPageNum, StepByOne, VirtAddr, VirtPageNum, VPNRange,
};
pub use page_table::{PageTable, PageTableEntry, PTEFlags};
pub use frame_allocator::{frame_alloc, FrameTracker};
pub use memory_set::{remap_test, KERNEL_SPACE, MapPermission, MemorySet};

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();

    KERNEL_SPACE.exclusive_access().activate();
}

pub fn translated_byte_buffer(
    token: usize,
    ptr: *const u8,
    len: usize,
) -> Vec<&'static mut [u8]> {
    let page_table = PageTable::from_token(token);
    let mut start = ptr as usize;
    let end = start + len;
    let mut v = Vec::new();

    while start < end {
        let start_va = VirtAddr::from(start);
        let mut vpn = start_va.floor();
        let ppn = page_table.translate(vpn).unwrap().ppn();

        vpn.step();

        let mut end_va: VirtAddr = vpn.into();
        end_va = end_va.min(VirtAddr::from(end));

        if end_va.page_offset() == 0 {
            v.push(&mut ppn.get_bytes_array()[start_va.page_offset()..]);
        } else {
            v.push(
                &mut ppn.get_bytes_array()
                    [start_va.page_offset()..end_va.page_offset()],
            );
        }

        start = end_va.into();
    }

    v
}
