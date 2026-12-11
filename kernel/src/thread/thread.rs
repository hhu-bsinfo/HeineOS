/*
 * CAUTION: This is not meant as a replacement for your existing framebuffer.rs
 *          It just contains additional code that you should copy into your own file.
 */

 impl Thread {

    /// Create a new user thread with the given entry function and mapping the frames for `app_image` 
    pub fn new_app_thread(entry: fn(), app_image: (PhysAddr,usize)) -> Box<Thread> {
            pages::map_user_app(pml4, app_image.0, app_image.1);

            thread.pml4_table = pml4;
            thread.user_stack = Some(user_stack);
        }

        thread
    }

}