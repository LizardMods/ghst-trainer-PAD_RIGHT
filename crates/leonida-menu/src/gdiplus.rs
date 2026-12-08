//! Picture files decoded by GDI+ (`gdiplus.dll`, with Windows), for the preview box ([`crate::picture`]). The DLL is
//! loaded by name on first use rather than imported, so GHST still loads where it is missing; GDI+ is started once
//! and left running for the life of the process. PNG, JPG and BMP are read (not WebP).

use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::Path;
use std::sync::OnceLock;

use windows_sys::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

use crate::picture::{MAX_SIDE, Picture};

/// `PixelFormat32bppPARGB`: premultiplied, in memory B, G, R, A.
const PARGB: i32 = 0x000E_200B;
const LOCK_READ: u32 = 1;
const OK: i32 = 0;

#[repr(C)]
struct StartupInput {
    version: u32,
    debug_callback: *const c_void,
    suppress_background_thread: i32,
    suppress_external_codecs: i32,
}

#[repr(C)]
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[repr(C)]
struct BitmapData {
    width: u32,
    height: u32,
    stride: i32,
    format: i32,
    scan0: *mut u8,
    reserved: usize,
}

/// What `GetProcAddress` returns.
type Proc = unsafe extern "system" fn() -> isize;
type Startup = unsafe extern "system" fn(*mut usize, *const StartupInput, *mut c_void) -> i32;
type FromFile = unsafe extern "system" fn(*const u16, *mut *mut c_void) -> i32;
type Size = unsafe extern "system" fn(*mut c_void, *mut u32) -> i32;
type Lock = unsafe extern "system" fn(*mut c_void, *const Rect, u32, i32, *mut BitmapData) -> i32;
type Unlock = unsafe extern "system" fn(*mut c_void, *mut BitmapData) -> i32;
type Dispose = unsafe extern "system" fn(*mut c_void) -> i32;

struct Api {
    from_file: FromFile,
    width: Size,
    height: Size,
    lock: Lock,
    unlock: Unlock,
    dispose: Dispose,
}

fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| {
        let name: Vec<u16> = "gdiplus.dll\0".encode_utf16().collect();
        // SAFETY: a NUL-terminated wide name; the module is kept loaded for the life of the process.
        let module = unsafe { LoadLibraryW(name.as_ptr()) };
        if module.is_null() {
            return None;
        }
        let get = |symbol: &[u8]| {
            // SAFETY: `symbol` is NUL-terminated and `module` is loaded.
            unsafe { GetProcAddress(module, symbol.as_ptr()) }
        };
        // SAFETY: each pointer is transmuted to the documented signature of the export it was looked up by.
        let api = unsafe {
            let startup = std::mem::transmute::<Proc, Startup>(get(b"GdiplusStartup\0")?);
            let api = Api {
                from_file: std::mem::transmute::<Proc, FromFile>(get(b"GdipCreateBitmapFromFile\0")?),
                width: std::mem::transmute::<Proc, Size>(get(b"GdipGetImageWidth\0")?),
                height: std::mem::transmute::<Proc, Size>(get(b"GdipGetImageHeight\0")?),
                lock: std::mem::transmute::<Proc, Lock>(get(b"GdipBitmapLockBits\0")?),
                unlock: std::mem::transmute::<Proc, Unlock>(get(b"GdipBitmapUnlockBits\0")?),
                dispose: std::mem::transmute::<Proc, Dispose>(get(b"GdipDisposeImage\0")?),
            };
            let input = StartupInput {
                version: 1,
                debug_callback: std::ptr::null(),
                suppress_background_thread: 0,
                suppress_external_codecs: 0,
            };
            let mut token = 0usize;
            if startup(&mut token, &input, std::ptr::null_mut()) != OK {
                return None;
            }
            api
        };
        Some(api)
    })
    .as_ref()
}

/// The picture in `path` as premultiplied RGBA, or `None` if GDI+ cannot read it or it is larger than
/// [`MAX_SIDE`].
pub fn decode(path: &Path) -> Option<Picture> {
    let api = api()?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut bitmap: *mut c_void = std::ptr::null_mut();
    // SAFETY: a NUL-terminated wide path; `bitmap` receives a GDI+ bitmap, disposed below.
    if unsafe { (api.from_file)(wide.as_ptr(), &mut bitmap) } != OK || bitmap.is_null() {
        return None;
    }
    let out = read(api, bitmap);
    // SAFETY: `bitmap` came from GdipCreateBitmapFromFile and is disposed once.
    unsafe { (api.dispose)(bitmap) };
    out
}

fn read(api: &Api, bitmap: *mut c_void) -> Option<Picture> {
    let (mut w, mut h) = (0u32, 0u32);
    // SAFETY: `bitmap` is a live GDI+ image.
    unsafe {
        if (api.width)(bitmap, &mut w) != OK || (api.height)(bitmap, &mut h) != OK {
            return None;
        }
    }
    if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
        return None;
    }
    let rect = Rect {
        x: 0,
        y: 0,
        w: w as i32,
        h: h as i32,
    };
    let mut data = BitmapData {
        width: 0,
        height: 0,
        stride: 0,
        format: 0,
        scan0: std::ptr::null_mut(),
        reserved: 0,
    };
    // SAFETY: the whole image, read-only, converted to 32-bit PARGB; unlocked below.
    if unsafe { (api.lock)(bitmap, &rect, LOCK_READ, PARGB, &mut data) } != OK || data.scan0.is_null() {
        return None;
    }
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h as isize {
        // SAFETY: GDI+ hands `height` rows of `stride` bytes from `scan0`, each holding `width` 4-byte pixels.
        let row = unsafe {
            std::slice::from_raw_parts(data.scan0.offset(y * data.stride as isize), w as usize * 4)
        };
        for px in row.as_chunks::<4>().0 {
            pixels.extend_from_slice(&[px[2], px[1], px[0], px[3]]);
        }
    }
    // SAFETY: the lock taken above.
    unsafe { (api.unlock)(bitmap, &mut data) };
    Some(Picture {
        width: w,
        height: h,
        pixels,
    })
}
