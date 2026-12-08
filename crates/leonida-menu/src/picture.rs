//! The pictures of the preview box under the menu (v0.5.1, Settings > Previews): PNG or JPG files the player puts in
//! `ghst-previews\vehicles\<model>.png` and `ghst-previews\weapons\<name>.png` beside the DLL. None are shipped or kept
//! in the repository. A file is decoded once (by GDI+ on Windows), fitted to the box's picture well, and kept; a
//! missing or unreadable file is remembered for a few seconds and the box shows "No picture" with the file it looked
//! for.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The folder beside the DLL.
pub const FOLDER: &str = "ghst-previews";
/// Files larger than this are not read.
pub const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
/// Pictures wider or taller than this are not used.
pub const MAX_SIDE: u32 = 4096;
const EXTENSIONS: [&str; 3] = ["png", "jpg", "jpeg"];
/// How long a missing picture is remembered before the folder is looked at again.
const MISS_FOR: Duration = Duration::from_secs(5);
/// Fitted pictures kept at once.
const KEEP: usize = 32;

/// What a preview shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Vehicle,
    Weapon,
}

impl Kind {
    /// The sub folder of [`FOLDER`].
    pub fn folder(self) -> &'static str {
        match self {
            Kind::Vehicle => "vehicles",
            Kind::Weapon => "weapons",
        }
    }

    /// The label at the right of the box's header.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Vehicle => "Vehicle",
            Kind::Weapon => "Weapon",
        }
    }
}

/// A premultiplied RGBA picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Reads one picture file (GDI+ on Windows).
pub type Decoder = fn(&Path) -> Option<Picture>;

struct Source {
    dir: PathBuf,
    decode: Decoder,
}

static SOURCE: Mutex<Option<Source>> = Mutex::new(None);
/// Tests that set the source hold this, as it is shared.
#[cfg(test)]
pub(crate) static TEST_LOCK: Mutex<()> = Mutex::new(());
type Fitted = HashMap<(Kind, String, u32, u32), (Option<Arc<Picture>>, Instant)>;
static CACHE: Mutex<Option<Fitted>> = Mutex::new(None);

/// Looks for pictures in `dir`'s [`FOLDER`] (the DLL's folder), read with the system's decoder.
#[cfg(windows)]
pub fn set_dir(dir: &Path) {
    set_source(dir, crate::gdiplus::decode);
}

/// Looks for pictures in `dir`'s [`FOLDER`], read with `decode`; forgets the pictures read so far.
pub fn set_source(dir: &Path, decode: Decoder) {
    *SOURCE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Source {
        dir: dir.join(FOLDER),
        decode,
    });
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The file name a picture is looked for under (the first of `.png`, `.jpg`, `.jpeg` that exists is read), as
/// shown in the "No picture" state: `ghst-previews/vehicles/banshee.png` (forward slashes, which Windows takes too
/// and the Dots face has).
pub fn shown_path(kind: Kind, key: &str) -> String {
    format!("{FOLDER}/{}/{key}.png", kind.folder())
}

/// A weapon's picture key: its name in lower case, every run of other characters one `-` ("Hawk & Little .38" is
/// `hawk-little-38`). A vehicle's key is its model name.
pub fn slug(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.is_empty() && !out.ends_with('-') {
            out.push('-');
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    out
}

/// The picture of `key`, fitted inside `w` x `h` (aspect kept), or `None` when there is no readable file.
pub fn fitted(kind: Kind, key: &str, w: u32, h: u32) -> Option<Arc<Picture>> {
    let id = (kind, key.to_owned(), w, h);
    {
        let cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((hit, at)) = cache.as_ref().and_then(|c| c.get(&id))
            && (hit.is_some() || at.elapsed() < MISS_FOR)
        {
            return hit.clone();
        }
    }
    let read = load(kind, key).map(|p| Arc::new(fit(&p, w, h)));
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    let cache = cache.get_or_insert_with(HashMap::new);
    if cache.len() >= KEEP {
        cache.clear();
    }
    cache.insert(id, (read.clone(), Instant::now()));
    read
}

fn load(kind: Kind, key: &str) -> Option<Picture> {
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        return None;
    }
    let (dir, decode) = {
        let source = SOURCE.lock().unwrap_or_else(|e| e.into_inner());
        let s = source.as_ref()?;
        (s.dir.join(kind.folder()), s.decode)
    };
    let path = EXTENSIONS
        .iter()
        .map(|e| dir.join(format!("{key}.{e}")))
        .find(|p| std::fs::metadata(p).is_ok_and(|m| m.is_file() && m.len() <= MAX_FILE_BYTES))?;
    let p = decode(&path)?;
    let ok = p.width > 0
        && p.height > 0
        && p.width <= MAX_SIDE
        && p.height <= MAX_SIDE
        && p.pixels.len() == (p.width * p.height * 4) as usize;
    ok.then_some(p)
}

/// `src` scaled to fit inside `w` x `h`, aspect kept: an area average when it shrinks, bilinear when it grows.
pub fn fit(src: &Picture, w: u32, h: u32) -> Picture {
    let s = (w as f32 / src.width as f32).min(h as f32 / src.height as f32);
    let dw = ((src.width as f32 * s).round() as u32).clamp(1, w.max(1));
    let dh = ((src.height as f32 * s).round() as u32).clamp(1, h.max(1));
    let mut pixels = vec![0u8; (dw * dh * 4) as usize];
    let (sw, sh) = (src.width as usize, src.height as usize);
    let at = |x: usize, y: usize, c: usize| f32::from(src.pixels[(y * sw + x) * 4 + c]);
    let (fx, fy) = (sw as f32 / dw as f32, sh as f32 / dh as f32);
    for y in 0..dh as usize {
        for x in 0..dw as usize {
            let mut out = [0f32; 4];
            if fx > 1.0 || fy > 1.0 {
                // The source pixels this one covers, averaged.
                let (x0, x1) = ((x as f32 * fx) as usize, (((x + 1) as f32 * fx).ceil() as usize).min(sw));
                let (y0, y1) = ((y as f32 * fy) as usize, (((y + 1) as f32 * fy).ceil() as usize).min(sh));
                let n = ((x1 - x0).max(1) * (y1 - y0).max(1)) as f32;
                for sy in y0..y1.max(y0 + 1) {
                    for sx in x0..x1.max(x0 + 1) {
                        for (c, o) in out.iter_mut().enumerate() {
                            *o += at(sx.min(sw - 1), sy.min(sh - 1), c);
                        }
                    }
                }
                out.iter_mut().for_each(|o| *o /= n);
            } else {
                let gx = ((x as f32 + 0.5) * fx - 0.5).clamp(0.0, (sw - 1) as f32);
                let gy = ((y as f32 + 0.5) * fy - 0.5).clamp(0.0, (sh - 1) as f32);
                let (x0, y0) = (gx as usize, gy as usize);
                let (x1, y1) = ((x0 + 1).min(sw - 1), (y0 + 1).min(sh - 1));
                let (tx, ty) = (gx - x0 as f32, gy - y0 as f32);
                for (c, o) in out.iter_mut().enumerate() {
                    let top = at(x0, y0, c) * (1.0 - tx) + at(x1, y0, c) * tx;
                    let bot = at(x0, y1, c) * (1.0 - tx) + at(x1, y1, c) * tx;
                    *o = top * (1.0 - ty) + bot * ty;
                }
            }
            let i = (y * dw as usize + x) * 4;
            for c in 0..4 {
                pixels[i + c] = out[c].round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Picture {
        width: dw,
        height: dh,
        pixels,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, rgba: [u8; 4]) -> Picture {
        Picture {
            width: w,
            height: h,
            pixels: rgba.iter().copied().cycle().take((w * h * 4) as usize).collect(),
        }
    }

    #[test]
    fn pictures_fit_the_well_with_their_aspect() {
        let p = fit(&solid(1000, 500, [10, 20, 30, 255]), 464, 216);
        assert_eq!((p.width, p.height), (432, 216));
        assert!(p.pixels.chunks(4).all(|c| c == [10, 20, 30, 255]));
        let p = fit(&solid(100, 100, [200, 0, 0, 255]), 464, 216);
        assert_eq!((p.width, p.height), (216, 216));
        assert!(p.pixels.chunks(4).all(|c| c == [200, 0, 0, 255]));
        let p = fit(&solid(4000, 10, [1, 2, 3, 4]), 464, 216);
        assert_eq!((p.width, p.height), (464, 1));
    }

    #[test]
    fn weapon_keys_are_slugs_and_no_two_weapons_share_one() {
        assert_eq!(slug("Hawk & Little .38"), "hawk-little-38");
        assert_eq!(slug("Golf Club (driver)"), "golf-club-driver");
        assert_eq!(slug("Duke 1922"), "duke-1922");
        let slugs: std::collections::HashSet<_> = crate::catalog::WEAPONS.iter().map(|w| slug(w.name)).collect();
        assert_eq!(slugs.len(), crate::catalog::WEAPONS.len());
        assert_eq!(shown_path(Kind::Vehicle, "banshee"), "ghst-previews/vehicles/banshee.png");
    }

    #[test]
    fn a_picture_is_read_once_from_the_folder_and_a_missing_one_is_none() {
        let dir = std::env::temp_dir().join(format!("ghst-pictures-{}", std::process::id()));
        std::fs::create_dir_all(dir.join(FOLDER).join("vehicles")).unwrap();
        std::fs::write(dir.join(FOLDER).join("vehicles").join("banshee.jpg"), b"x").unwrap();
        fn decode(p: &Path) -> Option<Picture> {
            p.ends_with("banshee.jpg").then(|| Picture {
                width: 2,
                height: 1,
                pixels: vec![255; 8],
            })
        }
        let _one = TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_source(&dir, decode);
        let p = fitted(Kind::Vehicle, "banshee", 464, 216).expect("read");
        assert_eq!((p.width, p.height), (432, 216));
        assert!(fitted(Kind::Vehicle, "nothing", 464, 216).is_none());
        assert!(fitted(Kind::Vehicle, "..\\banshee", 464, 216).is_none());
        assert!(fitted(Kind::Weapon, "banshee", 464, 216).is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
