/*
 * CAUTION: This is not meant as a replacement for your existing framebuffer.rs
 *          It just contains additional code that you should copy into your own file.
 */


 impl Scheduler {

    /// Get the ID of the currently active process.
    pub fn get_active_pid(&self) -> usize {
        let state = self.state.lock();
        state.active_thread.as_ref().unwrap().process_id()
    }

    /// Create a new process that runs the given application.
    pub fn spawn_process(&self, app_path: &str) -> Option<usize> {
        todo!("Spawn new process for '{}'", app_path);

        // Try to read the app image from the filesystem using `read_app_image` 

        // Set the entry function to `USER_CODE_VIRT_START` 
        let entry = unsafe { core::mem::transmute(USER_CODE_VIRT_START as *const u8) };

        // Create a new user thread that runs the application using `new_app_thread`

        self.ready(thread);
        Some(1)
    }


    /// Read the application at the given path from the filesystem.
    /// The application is loaded into physical memory, and the address and size in bytes are returned.
    /// Memory is allocated using the physical page frame allocator and must be freed manually by the caller.
    pub fn read_app_image(path: &str) -> Option<(PhysAddr, usize)> {
        todo!("Loading app image from '{}'", path);
    }

}