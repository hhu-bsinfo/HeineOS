/*
 * CAUTION: This is not meant as a replacement for your existing frames.rs
 *          It just contains additional code that you should copy into your own file.
 */





/// There might be memory beyond free RAM, e.g. LOAD_DATA (multiboot info and initrd)
/// We need to adjust `max_phys_addr` in the allocator so kernel mapping includes everything
fn adjust_max_physical_address(memory_map: &MemoryMapOwned) {
    let mut allocator = FRAME_ALLOCATOR.lock();

    // Map all RAM, not only free RAM: multiboot info and initrd live in LOADER_DATA
    let ram_end = memory_map.entries()
        .filter(|e| e.ty != MemoryType::MMIO
                 && e.ty != MemoryType::MMIO_PORT_SPACE
                 && e.ty != MemoryType::RESERVED)
        .map(|e| e.phys_start + e.page_count * PAGE_SIZE as u64)
        .max()
        .unwrap_or(0);
    allocator.extend_max_phys_addr(PhysAddr::new(ram_end));
    
    info!("maxphys-addr = {:?}", allocator.max_phys_addr());
}

