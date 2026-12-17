use linked_list_allocator::LockedHeap;

#[global_allocator]
static ALLOCATOR: LockedHeap = LockedHeap::empty();

extern "C" {
    static __heap_start: u8;
    static __heap_end: u8;
}

pub fn init_heap() {
    unsafe {
        let heap_start = &__heap_start as *const u8 as usize;
        let heap_end = &__heap_end as *const u8 as usize;
        ALLOCATOR.lock().init(heap_start as *mut u8, heap_end - heap_start);
    }
}

pub fn used_memory_kb() -> usize {
    ALLOCATOR.lock().used() / 1024
}

pub fn free_memory_kb() -> usize {
    ALLOCATOR.lock().free() / 1024
}
