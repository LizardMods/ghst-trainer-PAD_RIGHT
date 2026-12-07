//! One copy of GHST per game process. On the Original CNF build of LARP, which has no mods folder, GHST is loaded
//! by `tools/ghst-inject.cmd`; if it is also in a mods folder, or the injector is run twice, a second copy from
//! another path would attach again and hook the title, read the keys and draw the menu a second time. A named
//! mutex per process (`Local\ghst-trainer-<pid>`) is claimed on attach; a later copy finds it taken and does
//! nothing.

use std::sync::atomic::{AtomicIsize, Ordering};

use windows_sys::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows_sys::Win32::System::Threading::{CreateMutexW, GetCurrentProcessId};

/// The claimed mutex, kept open (so claimed) for the life of the process.
static CLAIMED: AtomicIsize = AtomicIsize::new(0);

/// The mutex name for a process.
pub fn mutex_name(pid: u32) -> String {
    format!("Local\\ghst-trainer-{pid}")
}

/// Whether this copy is the first GHST in this process (and so may start). If the mutex cannot be made at all,
/// this copy starts, as before.
pub fn claim() -> bool {
    let name: Vec<u16> = mutex_name(unsafe { GetCurrentProcessId() })
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    // SAFETY: a NUL-terminated name; no security attributes.
    let handle: HANDLE = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return true;
    }
    // SAFETY: right after the call.
    let existed = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if existed {
        // SAFETY: our handle to the existing mutex.
        unsafe { windows_sys::Win32::Foundation::CloseHandle(handle) };
        return false;
    }
    CLAIMED.store(handle as isize, Ordering::Relaxed);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mutex_is_named_per_process_in_the_local_namespace() {
        assert_eq!(mutex_name(4242), "Local\\ghst-trainer-4242");
    }
}
