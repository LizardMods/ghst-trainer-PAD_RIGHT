//! Where the trainer meets the title: a DLL-load notification for the loader's images (VIctory and Darner, its
//! renamed successor, map the game's executable, then the title's DLLs, each as `victory-image-<hash>.dll` or
//! `darner-image-<hash>.dll` with `LoadLibraryExW` and `IMAGE_FILE_DLL` set, `crates/{victory,darner}-loader/src/
//! {prepare,windows}.rs`, after the mods folder's DLLs are loaded and before any title code runs), the list of
//! loaded modules the watchdog looks through, and the one change made to the game's code: its call of the cheat
//! input function sent through a jump near the image to `game_actions::frame_hook`.

/// The loaders whose mapped copies of the title GHST knows: the file-name prefix and the loader's name.
/// Darner (`darner-loader/src/prepare.rs`, `PreparedImage::file_name`) names them `darner-image-<16 hex>.dll` or
/// `darner-image-<16 hex>-p<8 hex>.dll`; VIctory (`victory-loader/src/prepare.rs`) the same with `victory-image-`.
/// LARP (the CNF builds: the original CNF-Larp and the community fork) names its copy `larp-image-<16 hex>.dll`
/// (`crates/larp-loader/src/prepare.rs`, `PreparedImage::file_name`, in both).
const LOADERS: [(&str, &str); 3] = [
    ("darner-image-", "Darner"),
    ("victory-image-", "VIctory"),
    ("larp-image-", "LARP"),
];

/// Which loader mapped a module, by its file name (`<loader>-image-<hash>[-p<hash>].dll`); `None` for any other
/// module.
pub fn title_image_loader(name: &str) -> Option<&'static str> {
    let name = name.to_ascii_lowercase();
    let stem = name.strip_suffix(".dll")?;
    LOADERS.iter().find_map(|(prefix, loader)| {
        let hash = stem.strip_prefix(prefix)?;
        let hex = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit());
        let named = match hash.split_once("-p") {
            Some((hash, patches)) => hex(hash) && hex(patches),
            None => hex(hash),
        };
        named.then_some(*loader)
    })
}

/// Which loader the host program is, by its file name: what the log's first line says about the run.
pub fn host_loader(exe: &str) -> &'static str {
    let exe = exe.to_ascii_lowercase();
    if exe.starts_with("darner") {
        "Darner: it maps the title as darner-image-*.dll"
    } else if exe.starts_with("victory") {
        "VIctory or Darner (Darner can run as victory.exe); the image's name decides, see the init: line that finds it"
    } else if exe.starts_with("larp") {
        "LARP (CNF): it maps the title as larp-image-*.dll"
    } else {
        "not Darner, VIctory or LARP by its name; the title is looked for as darner-image-*.dll, victory-image-*.dll or larp-image-*.dll"
    }
}

/// Whether a module's file name is a loader's mapping of the title ([`title_image_loader`]).
pub fn is_title_image(name: &str) -> bool {
    title_image_loader(name).is_some()
}

/// Addresses to try for memory within a `call rel32`'s reach of `at`: 1 MiB steps, nearest first, both sides,
/// up to 1.75 GiB away (inside the ±2 GiB the call reaches, with room for the stub itself).
pub fn near_candidates(at: usize) -> impl Iterator<Item = usize> {
    let at = at & !0xFFFF;
    (0x10_0000..0x7000_0000usize)
        .step_by(0x10_0000)
        .flat_map(move |d| [at.checked_sub(d), at.checked_add(d)])
        .flatten()
}

/// The rel32 bytes a hooked call site holds before it is changed: the call to the function right after it.
pub const CALL_BEFORE: [u8; 4] = [0x07, 0, 0, 0];

#[cfg(windows)]
pub use imp::{loaded_modules, redirect_call, watch_images};

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use leonida_sites::sites::{call_distance, far_jump};
    use windows_sys::Win32::Foundation::HMODULE;
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, MEM_RESERVE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE,
        VirtualAlloc, VirtualProtect,
    };
    use windows_sys::Win32::System::ProcessStatus::{K32EnumProcessModules, K32GetModuleBaseNameW};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    use crate::game_actions;
    use crate::log::line as log;

    #[repr(C)]
    struct UnicodeString {
        length: u16,
        maximum_length: u16,
        buffer: *const u16,
    }

    /// `LDR_DLL_LOADED_NOTIFICATION_DATA`.
    #[repr(C)]
    struct Loaded {
        flags: u32,
        full_name: *const UnicodeString,
        base_name: *const UnicodeString,
        base: *mut c_void,
        size: u32,
    }

    const LDR_DLL_NOTIFICATION_REASON_LOADED: u32 = 1;

    type Notification = unsafe extern "system" fn(u32, *const Loaded, *mut c_void);
    type Register =
        unsafe extern "system" fn(u32, Notification, *mut c_void, *mut *mut c_void) -> i32;

    /// Asks ntdll to tell [`loaded`] of every DLL mapped from now on.
    pub fn watch_images() {
        // SAFETY: ntdll is in every process; the names are NUL-terminated.
        let register = unsafe {
            let ntdll = GetModuleHandleW(windows_sys::w!("ntdll.dll"));
            GetProcAddress(ntdll, c"LdrRegisterDllNotification".as_ptr().cast())
        };
        let Some(register) = register else {
            game_actions::set_off("ntdll has no LdrRegisterDllNotification");
            return;
        };
        // SAFETY: the function's documented signature.
        let register = unsafe {
            std::mem::transmute::<unsafe extern "system" fn() -> isize, Register>(register)
        };
        let mut cookie = std::ptr::null_mut();
        // SAFETY: a callback of this DLL, which is never unloaded while the title runs; the cookie is not used
        // again (the notification stays for the life of the process).
        let status = unsafe { register(0, loaded, std::ptr::null_mut(), &mut cookie) };
        if status < 0 {
            game_actions::set_off(&format!(
                "the DLL-load notification could not be registered ({status:#x})"
            ));
        } else {
            log(
                "init: waiting for the loader to map the title (darner-image-*.dll from Darner, victory-image-*.dll from VIctory, larp-image-*.dll from LARP/CNF)",
            );
        }
    }

    /// The loader's notification, under its lock. For any other DLL it compares the name and returns. For an image of
    /// Darner's or VIctory's it hands it to `game_actions::offer_image`, which redirects the game's one call before
    /// `LoadLibraryExW` returns to the loader (so before any game code runs) and leaves every scan to a thread of ours.
    unsafe extern "system" fn loaded(reason: u32, data: *const Loaded, _: *mut c_void) {
        if reason != LDR_DLL_NOTIFICATION_REASON_LOADED || data.is_null() {
            return;
        }
        // SAFETY: the loader's data for this call.
        let data = unsafe { &*data };
        // SAFETY: as above: a counted UTF-16 name.
        let name = unsafe {
            let name = &*data.base_name;
            String::from_utf16_lossy(std::slice::from_raw_parts(
                name.buffer,
                usize::from(name.length / 2),
            ))
        };
        if !super::is_title_image(&name) {
            return;
        }
        // SAFETY: an image of the loader's, just mapped; Darner and VIctory never unload it.
        if catch_unwind(AssertUnwindSafe(|| unsafe {
            game_actions::offer_image(data.base as usize, &name, true)
        }))
        .is_err()
        {
            game_actions::set_off("looking at the game's image failed (a panic; see above)");
        }
    }

    /// The modules loaded in this process now: base and file name.
    pub fn loaded_modules() -> Vec<(usize, String)> {
        // SAFETY: a pseudo handle to our own process; nothing to close.
        let process = unsafe { GetCurrentProcess() };
        let mut modules: Vec<HMODULE> = vec![std::ptr::null_mut(); 1024];
        loop {
            let mut needed = 0u32;
            let bytes = u32::try_from(modules.len() * size_of::<HMODULE>()).unwrap_or(u32::MAX);
            // SAFETY: our own process; the buffer holds `bytes` bytes.
            if unsafe { K32EnumProcessModules(process, modules.as_mut_ptr(), bytes, &mut needed) }
                == 0
            {
                log("init: the process's modules could not be listed");
                return Vec::new();
            }
            let count = needed as usize / size_of::<HMODULE>();
            if count <= modules.len() {
                modules.truncate(count);
                break;
            }
            modules.resize(count + 64, std::ptr::null_mut());
        }
        modules
            .into_iter()
            .filter_map(|module| {
                let mut name = [0u16; 260];
                // SAFETY: a module of our process; the buffer holds 260 UTF-16 units.
                let len = unsafe { K32GetModuleBaseNameW(process, module, name.as_mut_ptr(), 260) }
                    as usize;
                (len > 0).then(|| {
                    (
                        module as usize,
                        String::from_utf16_lossy(&name[..len.min(260)]),
                    )
                })
            })
            .collect()
    }

    /// One page of executable memory within `call rel32` reach of `at`.
    fn near(at: usize) -> Option<usize> {
        super::near_candidates(at).find_map(|place| {
            // SAFETY: reserves free memory at that address, or fails.
            let got = unsafe {
                VirtualAlloc(
                    place as *const c_void,
                    0x1000,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_READWRITE,
                )
            };
            (!got.is_null()).then_some(got as usize)
        })
    }

    /// Sends the `call rel32` at `call` to `to` through a jump in memory near it. The call must still be the
    /// call to the function right after it ([`super::CALL_BEFORE`]), or nothing is changed.
    ///
    /// # Safety
    /// `call` is a call instruction in the title's mapped code; `to` is a function that stays loaded and takes and
    /// gives what the called function does. A thread may be running that code (a late hook): the displacement is
    /// written with one 4-byte store, so it sees the old call or the new one (unless those four bytes cross a
    /// cache line, which this call's do not in VIper's build).
    pub unsafe fn redirect_call(call: usize, to: usize) -> Result<(), String> {
        let at = call + 1;
        // SAFETY: the caller's contract: mapped code.
        let now = unsafe { std::slice::from_raw_parts(at as *const u8, 4) };
        if now != super::CALL_BEFORE {
            return Err(format!(
                "the call's bytes are {now:02x?}, not the expected ones (changed by someone else?)"
            ));
        }
        let stub = near(call).ok_or("no free memory near the title's code for the jump")?;
        let distance = call_distance(call, stub).ok_or("the jump is out of the call's reach")?;
        let jump = far_jump(to);
        let mut old = 0;
        // SAFETY: our fresh page: the jump written, then made executable and read-only.
        unsafe {
            std::ptr::copy_nonoverlapping(jump.as_ptr(), stub as *mut u8, jump.len());
            if VirtualProtect(stub as *const c_void, 0x1000, PAGE_EXECUTE_READ, &mut old) == 0 {
                return Err("the jump's page could not be made executable".into());
            }
        }
        // SAFETY: the four bytes of the call's displacement, writable for the write only.
        unsafe {
            if VirtualProtect(at as *const c_void, 4, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
                return Err("the title's code could not be made writable".into());
            }
            std::ptr::write_unaligned(at as *mut u32, u32::from_le_bytes(distance));
            let mut ignored = 0;
            VirtualProtect(at as *const c_void, 4, old, &mut ignored);
            FlushInstructionCache(GetCurrentProcess(), at as *const c_void, 4);
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use std::sync::atomic::{AtomicBool, Ordering};

        use super::*;

        unsafe extern "win64" fn after() -> u64 {
            1
        }
        static HOOKED: AtomicBool = AtomicBool::new(false);
        extern "win64" fn hook() -> u64 {
            HOOKED.store(true, Ordering::Relaxed);
            2
        }

        /// A made-up function that calls the next one, `call +7; ret; ...`, redirected and run.
        #[test]
        fn a_redirected_call_runs_the_hook() {
            // SAFETY: fresh memory of ours, written, then run as code.
            unsafe {
                let code = VirtualAlloc(
                    std::ptr::null(),
                    0x1000,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                ) as *mut u8;
                assert!(!code.is_null());
                // call +7; ret; (padding); then: mov rax, after; jmp rax.
                let mut bytes = vec![
                    0xE8, 0x07, 0, 0, 0, 0xC3, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC, 0xCC,
                ];
                bytes.extend_from_slice(&[0x48, 0xB8]);
                bytes.extend_from_slice(
                    &(after as unsafe extern "win64" fn() -> u64 as usize as u64).to_le_bytes(),
                );
                bytes.extend_from_slice(&[0xFF, 0xE0]);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), code, bytes.len());
                let run = std::mem::transmute::<*mut u8, unsafe extern "win64" fn() -> u64>(code);
                assert_eq!(run(), 1);
                redirect_call(code as usize, hook as extern "win64" fn() -> u64 as usize).unwrap();
                assert_eq!(run(), 2);
                assert!(HOOKED.load(Ordering::Relaxed));
                // A second time: the bytes are no longer the expected ones.
                assert!(
                    redirect_call(code as usize, hook as extern "win64" fn() -> u64 as usize)
                        .is_err()
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_titles_image_is_known_by_its_name() {
        assert!(is_title_image("victory-image-0123456789abcdef.dll"));
        assert!(is_title_image(
            "VICTORY-IMAGE-0123456789abcdef-p01234567.DLL"
        ));
        assert!(!is_title_image("victory.exe"));
        assert!(!is_title_image("ghst-trainer.dll"));
        assert!(!is_title_image("victory-image-0123.exe"));
    }

    #[test]
    fn the_host_program_names_its_loader() {
        assert!(host_loader("darner.exe").starts_with("Darner"));
        assert!(host_loader("Darner.EXE").starts_with("Darner"));
        assert!(host_loader("victory.exe").starts_with("VIctory or Darner"));
        assert!(host_loader("VIctory.exe").contains("image's name decides"));
        assert!(host_loader("launcher.exe").starts_with("not Darner, VIctory or LARP"));
        assert!(host_loader("larp.exe").starts_with("LARP (CNF)"));
        assert!(host_loader("LARP.EXE").contains("larp-image-*.dll"));
    }

    #[test]
    fn larps_images_are_the_titles_too() {
        assert_eq!(
            title_image_loader("larp-image-0123456789abcdef.dll"),
            Some("LARP")
        );
        assert_eq!(
            title_image_loader("LARP-IMAGE-0123456789ABCDEF.DLL"),
            Some("LARP")
        );
        for other in [
            "larp.exe",
            "larp-image-0123456789abcdef.exe",
            "larp-image-.dll",
            "larp-hle.dll",
            "larp-image-xyz.dll",
            "my-larp-image-0123456789abcdef.dll",
        ] {
            assert_eq!(title_image_loader(other), None, "{other}");
        }
    }

    #[test]
    fn darners_images_are_the_titles_too_and_say_whose_they_are() {
        assert_eq!(
            title_image_loader("darner-image-0123456789abcdef.dll"),
            Some("Darner")
        );
        assert_eq!(
            title_image_loader("darner-image-0123456789abcdef-p0a1b2c3d.dll"),
            Some("Darner")
        );
        assert_eq!(
            title_image_loader("Darner-Image-0123456789ABCDEF-P0A1B2C3D.DLL"),
            Some("Darner")
        );
        assert_eq!(
            title_image_loader("victory-image-0123456789abcdef-p01234567.dll"),
            Some("VIctory")
        );
        for other in [
            "darner.exe",
            "darner-image-0123456789abcdef.exe",
            "darner-image-.dll",
            "darner-image-0123-p.dll",
            "darner-image-xyz.dll",
            "darner-hle.dll",
            "darner-image-0123456789abcdef.dll.bak",
            "my-darner-image-0123456789abcdef.dll",
            "ghst-trainer.dll",
            "game_scarlett_master.exe",
        ] {
            assert_eq!(title_image_loader(other), None, "{other}");
        }
    }

    #[test]
    fn memory_is_looked_for_nearest_first_and_within_reach() {
        let at = 0x7FF6_1234_5678usize;
        let first: Vec<usize> = near_candidates(at).take(4).collect();
        assert_eq!(
            first,
            [
                0x7FF6_1224_0000,
                0x7FF6_1244_0000,
                0x7FF6_1214_0000,
                0x7FF6_1254_0000
            ]
        );
        assert!(
            near_candidates(at)
                .all(|p| p.abs_diff(at) < 0x7000_0000 + 0x1_0000 && p % 0x1_0000 == 0)
        );
        // Near the bottom of the address space only the side above is tried.
        assert!(near_candidates(0x20_0000).all(|p| p < 0x7100_0000));
        assert_eq!(near_candidates(0x20_0000).next(), Some(0x10_0000));
    }
}
