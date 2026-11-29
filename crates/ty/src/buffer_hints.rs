//! Ask Linux to use transparent huge pages for individual large allocations.
//! Advice applies to the mapping and can outlive the allocation if jemalloc
//! reuses its pages. Only short-lived checks enable the policy.

use std::alloc::{GlobalAlloc, Layout};
use std::ffi::{CStr, c_char};
use std::ptr;
use std::sync::atomic::{AtomicUsize, Ordering};

use tikv_jemallocator::Jemalloc;

const MIN_BYTES: usize = 64 * 1024;
static PAGE_SIZE: AtomicUsize = AtomicUsize::new(0);

pub(super) struct HintingJemalloc;

/// Resolve process-wide settings once, outside the allocation path. A zero
/// page size keeps all hints disabled if any prerequisite is missing.
#[expect(unsafe_code)]
pub(super) fn enable() {
    // SAFETY: jemalloc's configuration pointer is initialized before main
    // and this binary never changes it.
    if unsafe { tikv_jemalloc_sys::malloc_conf.is_some() }
        || std::env::var_os("_RJEM_MALLOC_CONF").is_some()
        || std::env::var_os("MALLOC_CONF").is_some()
        || ["/etc/_rjem_malloc.conf", "/etc/malloc.conf"]
            .iter()
            .any(|path| {
                !std::fs::symlink_metadata(path)
                    .is_err_and(|err| err.kind() == std::io::ErrorKind::NotFound)
            })
        || !std::fs::read_to_string("/sys/kernel/mm/transparent_hugepage/enabled")
            .is_ok_and(|setting| setting.contains("[madvise]"))
    {
        return;
    }

    // SAFETY: config.malloc_conf is a pointer to a static, NUL-terminated
    // string. Ignore builds that bake custom options into jemalloc.
    let mut config: *const c_char = ptr::null();
    let mut size = size_of::<*const c_char>();
    let status = unsafe {
        tikv_jemalloc_sys::mallctl(
            c"config.malloc_conf".as_ptr(),
            ptr::from_mut(&mut config).cast(),
            &raw mut size,
            ptr::null_mut(),
            0,
        )
    };
    if status != 0
        || size != size_of::<*const c_char>()
        || config.is_null()
        || !unsafe { CStr::from_ptr(config) }.is_empty()
    {
        return;
    }

    // SAFETY: sysconf takes a recognized integer selector and no pointers.
    if let Ok(page) = usize::try_from(unsafe { libc::sysconf(libc::_SC_PAGESIZE) })
        && page.is_power_of_two()
    {
        PAGE_SIZE.store(page, Ordering::Relaxed);
    }
}

/// Return the offset and length of the complete native pages within a
/// buffer, leaving partial pages shared with adjacent allocations alone.
fn interior_pages(addr: usize, bytes: usize, page: usize) -> Option<(usize, usize)> {
    let offset = addr.wrapping_neg() & (page - 1);
    let len = bytes.checked_sub(offset)? & !(page - 1);
    (len != 0).then_some((offset, len))
}

/// This path must remain allocation-free and must never unwind.
#[inline]
#[expect(unsafe_code)]
fn hint(ptr: *mut u8, bytes: usize) {
    if bytes < MIN_BYTES || ptr.is_null() {
        return;
    }
    let page = PAGE_SIZE.load(Ordering::Relaxed);
    if page == 0 {
        return;
    }
    if let Some((offset, len)) = interior_pages(ptr.addr(), bytes, page) {
        // SAFETY: The allocation just succeeded. The advice covers only full
        // pages within it, and MADV_HUGEPAGE preserves their contents.
        unsafe {
            libc::madvise(ptr.add(offset).cast(), len, libc::MADV_HUGEPAGE);
        }
    }
}

// SAFETY: All operations pass the original pointer, size, and alignment to
// jemalloc. Advice leaves ownership and the returned allocation unchanged.
#[expect(unsafe_code)]
unsafe impl GlobalAlloc for HintingJemalloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller supplies a valid layout.
        let ptr = unsafe { Jemalloc.alloc(layout) };
        hint(ptr, layout.size());
        ptr
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        // SAFETY: The caller supplies a valid layout.
        let ptr = unsafe { Jemalloc.alloc_zeroed(layout) };
        hint(ptr, layout.size());
        ptr
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        // SAFETY: The caller supplies a live allocation, its layout, and a valid new size.
        let ptr = unsafe { Jemalloc.realloc(ptr, layout, new_size) };
        hint(ptr, new_size);
        ptr
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: The caller supplies the original allocation and layout.
        unsafe { Jemalloc.dealloc(ptr, layout) }
    }
}

#[cfg(test)]
mod tests {
    use super::interior_pages;

    #[test]
    fn complete_pages_only() {
        const PAGE: usize = 4096;
        assert_eq!(interior_pages(PAGE, PAGE, PAGE), Some((0, PAGE)));
        assert_eq!(interior_pages(PAGE + 1, PAGE, PAGE), None);
        assert_eq!(
            interior_pages(PAGE + 1, 2 * PAGE, PAGE),
            Some((PAGE - 1, PAGE))
        );
        assert_eq!(interior_pages(PAGE - 1, 1, PAGE), None);
        assert_eq!(interior_pages(PAGE - 1, PAGE + 1, PAGE), Some((1, PAGE)));
        assert_eq!(interior_pages(PAGE, PAGE - 1, PAGE), None);
    }

    #[test]
    fn respects_native_page_size() {
        const PAGE: usize = 16 * 1024;
        assert_eq!(
            interior_pages(PAGE + 16, 3 * PAGE, PAGE),
            Some((PAGE - 16, 2 * PAGE))
        );
    }
}
