/*
 * CAUTION: This is not meant as a replacement for your existing framebuffer.rs
 *          It just contains additional code that you should copy into your own file.
 */


use crate::consts::USER_CODE_VIRT_START;


impl PageTableEntry {


    /// Map existing frames in a level 1 page table.
    /// This function is used by `map()` and must not be called on higher level page tables.
    fn map_user_existing_frames(&mut self, pt_start_index: usize, pages_to_alloc: usize, start_frame_addr: PhysAddr) {
        todo!("map_user_existing_frames");
    }

}


/// Create a mapping for application code/data in the given virtual address space.
/// The application is mapped to the address USER_CODE_VIRT_START.
/// It must already be loaded into the physical memory, given by `app_data_start` and `app_data_len`.
pub unsafe fn map_user_app(pml4_table: &mut PageTable, app_data_start: PhysAddr, app_data_len: usize) {
    todo!("Mapping user app ({} pages) into address space [PML4 = 0x{:x}]",
        app_pages, pml4_table.as_phys_addr().raw());
}
