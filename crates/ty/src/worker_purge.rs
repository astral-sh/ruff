//! Reclaim free pages from jemalloc while the binary renders the final diagnostics.

use std::ffi::{CStr, CString, c_uint};
use std::ptr;

use tikv_jemalloc_sys::mallctl;

/// Give each worker a chance to reclaim its own cache and arena before the kernel
/// tears down the address space. Exit never waits for the broadcast to finish.
pub(super) fn start() {
    rayon::spawn_broadcast(|_| purge_worker());
}

/// Only jemalloc knows which pages are unused. Its purge may release free pages
/// even when other threads still hold live objects in the same arena.
#[expect(unsafe_code)]
fn purge_worker() {
    let mut arena: c_uint = 0;
    let mut len = size_of::<c_uint>();
    // SAFETY: `thread.arena` takes an unsigned int output and no input for a read.
    let status = unsafe {
        mallctl(
            c"thread.arena".as_ptr(),
            ptr::from_mut(&mut arena).cast(),
            &raw mut len,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0 || len != size_of::<c_uint>() {
        return;
    }

    let Ok(key) = CString::new(format!("arena.{arena}.purge")) else {
        return;
    };
    // Flush first so that empty slabs from this worker can also be purged.
    action(c"thread.tcache.flush");
    action(&key);
}

/// Both commands are best-effort and have no input or output value.
#[expect(unsafe_code)]
fn action(key: &CStr) {
    // SAFETY: The key is NUL terminated. jemalloc accepts null input and
    // output pointers for the tcache flush and arena purge commands.
    unsafe {
        mallctl(
            key.as_ptr(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            0,
        );
    }
}
