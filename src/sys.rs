//! Small OS-specific helpers (disk space, hidden files, time zone).

use std::path::Path;

#[cfg(windows)]
mod win {
    #[repr(C)]
    pub struct SystemTime(pub [u16; 8]);
    #[repr(C)]
    pub struct Tzi {
        pub bias: i32,
        pub std_name: [u16; 32],
        pub std_date: SystemTime,
        pub std_bias: i32,
        pub dl_name: [u16; 32],
        pub dl_date: SystemTime,
        pub dl_bias: i32,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        pub fn GetDiskFreeSpaceExW(dir: *const u16, avail: *mut u64, total: *mut u64, free: *mut u64) -> i32;
        pub fn GetTimeZoneInformation(tz: *mut Tzi) -> u32;
        pub fn FileTimeToSystemTime(ft: *const u64, st: *mut SystemTime) -> i32;
        pub fn SystemTimeToTzSpecificLocalTime(tz: *const Tzi, utc: *const SystemTime, local: *mut SystemTime) -> i32;
        pub fn SystemTimeToFileTime(st: *const SystemTime, ft: *mut u64) -> i32;
    }
}

/// (free bytes available to the user, total bytes)
pub fn disk_space(p: &Path) -> Option<(u64, u64)> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        let mut wide: Vec<u16> = p.as_os_str().encode_wide().collect();
        if !wide.ends_with(&[b'\\' as u16]) {
            wide.push(b'\\' as u16);
        }
        wide.push(0);
        let (mut a, mut t, mut f) = (0u64, 0u64, 0u64);
        let ok = unsafe { win::GetDiskFreeSpaceExW(wide.as_ptr(), &mut a, &mut t, &mut f) };
        if ok != 0 { Some((a, t)) } else { None }
    }
    #[cfg(not(windows))]
    {
        let _ = p;
        None
    }
}

pub fn is_hidden(de: &std::fs::DirEntry) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if let Ok(m) = de.metadata() {
            // HIDDEN | SYSTEM
            return m.file_attributes() & 0x6 != 0;
        }
        false
    }
    #[cfg(not(windows))]
    {
        de.file_name().to_string_lossy().starts_with('.')
    }
}

/// The user's Documents folder (also when Windows has moved it, e.g. to
/// OneDrive).
pub fn documents_dir() -> Option<std::path::PathBuf> {
    use std::path::PathBuf;
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        #[repr(C)]
        struct Guid(u32, u16, u16, [u8; 8]);
        #[link(name = "shell32")]
        unsafe extern "system" {
            fn SHGetKnownFolderPath(id: *const Guid, flags: u32, token: *mut core::ffi::c_void, out: *mut *mut u16) -> i32;
        }
        #[link(name = "ole32")]
        unsafe extern "system" {
            fn CoTaskMemFree(p: *mut core::ffi::c_void);
        }
        // FOLDERID_Documents
        let id = Guid(0xFDD39AD0, 0x238F, 0x46AF, [0xAD, 0xB4, 0x6C, 0x85, 0x48, 0x03, 0x69, 0xC7]);
        let mut out: *mut u16 = std::ptr::null_mut();
        let hr = unsafe { SHGetKnownFolderPath(&id, 0, std::ptr::null_mut(), &mut out) };
        let mut res = None;
        if hr == 0 && !out.is_null() {
            let mut n = 0;
            while unsafe { *out.add(n) } != 0 {
                n += 1;
            }
            let s = unsafe { std::slice::from_raw_parts(out, n) };
            res = Some(PathBuf::from(std::ffi::OsString::from_wide(s)));
        }
        if !out.is_null() {
            unsafe { CoTaskMemFree(out.cast()) };
        }
        res.or_else(|| std::env::var_os("USERPROFILE").map(|h| PathBuf::from(h).join("Documents")))
    }
    #[cfg(not(windows))]
    {
        let h = PathBuf::from(std::env::var_os("HOME")?);
        let d = h.join("Documents");
        Some(if d.is_dir() { d } else { h })
    }
}

#[cfg(test)]
#[test]
fn documents_folder_is_found() {
    let d = documents_dir().expect("Documents folder");
    assert!(d.is_dir(), "{}", d.display());
}

/// Seconds to add to UTC to get local time.
pub fn utc_offset_secs() -> i64 {
    #[cfg(windows)]
    {
        let mut tz: win::Tzi = unsafe { std::mem::zeroed() };
        let r = unsafe { win::GetTimeZoneInformation(&mut tz) };
        let extra = if r == 2 { tz.dl_bias } else { tz.std_bias };
        -((tz.bias + extra) as i64) * 60
    }
    #[cfg(not(windows))]
    {
        0
    }
}

/// Seconds to add to the UTC time `unix_secs` to get the local time *at that
/// moment* — summer/winter time of that date, not of today.
pub fn utc_offset_at(unix_secs: i64) -> i64 {
    #[cfg(windows)]
    {
        const EPOCH_DIFF: i64 = 11_644_473_600; // 1601 -> 1970
        let ft = ((unix_secs + EPOCH_DIFF).max(0) as u64) * 10_000_000;
        let mut utc = win::SystemTime([0; 8]);
        let mut local = win::SystemTime([0; 8]);
        let mut lft = 0u64;
        let ok = unsafe {
            win::FileTimeToSystemTime(&ft, &mut utc) != 0
                && win::SystemTimeToTzSpecificLocalTime(std::ptr::null(), &utc, &mut local) != 0
                && win::SystemTimeToFileTime(&local, &mut lft) != 0
        };
        if ok { (lft as i64 - ft as i64) / 10_000_000 } else { utc_offset_secs() }
    }
    #[cfg(not(windows))]
    {
        let _ = unix_secs;
        0
    }
}

/// Default paper (width, height) in WPU from the Windows locale.
pub fn default_paper() -> (i32, i32) {
    static P: std::sync::OnceLock<(i32, i32)> = std::sync::OnceLock::new();
    *P.get_or_init(|| {
        #[cfg(windows)]
        {
            #[link(name = "kernel32")]
            unsafe extern "system" {
                fn GetLocaleInfoEx(name: *const u16, lctype: u32, data: *mut u16, n: i32) -> i32;
            }
            let mut v = [0u16; 4];
            // LOCALE_IPAPERSIZE | LOCALE_RETURN_NUMBER
            let r = unsafe { GetLocaleInfoEx(std::ptr::null(), 0x100A | 0x2000_0000, v.as_mut_ptr(), 2) };
            if r > 0 {
                let code = v[0] as u32 | ((v[1] as u32) << 16);
                if code == 1 {
                    return (10200, 13200); // Letter
                }
                if code == 5 {
                    return (10200, 16800); // Legal
                }
                return (9921, 14031); // A4
            }
        }
        // macOS / Linux: the locale (LC_PAPER, LC_ALL, LANG); tests: Letter.
        // A Mac app started from Finder has none of these: use the region
        // set in System Settings.
        #[cfg(not(windows))]
        {
            if cfg!(test) {
                return (10200, 13200);
            }
            let loc = ["LC_PAPER", "LC_ALL", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty())).unwrap_or_default();
            let region = loc.split(['.', '@']).next().unwrap_or("").rsplit('_').next().unwrap_or("").to_ascii_uppercase();
            #[cfg(target_os = "macos")]
            let region = if loc.is_empty() { crate::macprint::system_region().unwrap_or_default() } else { region };
            if matches!(region.as_str(), "US" | "CA" | "MX" | "PH" | "CL" | "CO" | "VE" | "CR" | "GT" | "PR" | "SV" | "PA") {
                return (10200, 13200); // Letter
            }
        }
        #[allow(unreachable_code)]
        (9921, 14031)
    })
}

/// Local date/time now: (year, month, day, hour, minute, weekday 0=Sunday)
pub fn now_local() -> (i64, u32, u32, u32, u32, u32) {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
        + utc_offset_secs();
    let days = secs.div_euclid(86400);
    let rem = secs.rem_euclid(86400);
    let (y, m, d) = crate::filelist::civil_from_days(days);
    let wd = ((days + 4).rem_euclid(7)) as u32; // 1970-01-01 was Thursday
    (y, m, d, (rem / 3600) as u32, ((rem % 3600) / 60) as u32, wd)
}

thread_local! {
    /// Beeps asked for on this thread (tests count them; nothing sounds there).
    pub static BEEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// The system's default sound (Setup, Environment, Beep Options; BEEP of a
/// macro).  Silent in headless and test runs, and where the system has no
/// call for it without more libraries.
pub fn beep() {
    BEEPS.with(|b| b.set(b.get() + 1));
    if cfg!(test) || crate::links::HEADLESS.load(std::sync::atomic::Ordering::Relaxed) {
        return;
    }
    #[cfg(windows)]
    {
        #[link(name = "user32")]
        unsafe extern "system" {
            fn MessageBeep(kind: u32) -> i32;
        }
        // SAFETY: no pointers; plays the default sound without waiting.
        unsafe {
            MessageBeep(0);
        }
    }
}

/// The locale of the user (`de-DE`, `en_US.UTF-8`), if the system says.
pub fn system_locale() -> Option<String> {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetUserDefaultLocaleName(name: *mut u16, n: i32) -> i32;
        }
        let mut v = [0u16; 85];
        // SAFETY: the buffer is LOCALE_NAME_MAX_LENGTH characters long, as the call asks.
        let n = unsafe { GetUserDefaultLocaleName(v.as_mut_ptr(), v.len() as i32) };
        (n > 1).then(|| String::from_utf16_lossy(&v[..n as usize - 1]))
    }
    #[cfg(not(windows))]
    {
        ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|v| std::env::var(v).ok().filter(|s| !s.is_empty() && s != "C" && s != "POSIX"))
    }
}
