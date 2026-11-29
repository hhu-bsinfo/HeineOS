/*
 * CAUTION: This is not meant as a replacement for your existing frames.rs
 *          It just contains additional code that you should copy into your own file.
 */

impl<T> Once<T> {
    
    pub unsafe fn get_mut(&self) -> Option<&mut T> {
        // Check if the value has been initialized
        match self.initialized.load(Ordering::Acquire) {
            true => unsafe { Some(self.value.as_mut_unchecked().assume_init_mut()) },
            false => None // Value is not initialized yet
        }
    }

}
