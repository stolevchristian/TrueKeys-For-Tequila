//! The runtime as a mod for Tequila's native version (`--features asi`, `mods\truekeys.asi`).
//!
//! That version is the game's own exe with two sections added at its end, started by Windows as a
//! program: no byte of the game's code moves, and its FidelityFX loader is never loaded, so the
//! stand-in (standin.rs) doesn't get to run. It does load the files in its `mods` folder, on the
//! first thread, before its own changes go in and before any code of the game's runs.
//!
//! In the added section `.pcdata` stands what the program was made from. Any other process, the
//! classic version (whose program is tequila.exe) among them, is left alone.

use core::ffi::c_void;

use crate::{truekeys_start, TRUEKEYS_IMPORT_DIR};

/// The supported build: its link time stamp, image size and import directory (as standin.rs).
const BUILD_TIME_STAMP: u32 = 0x6AF7_83D4;
const BUILD_IMAGE_SIZE: u32 = 0x0B06_D000;
const BUILD_IMPORT_DIR: [u32; 2] = [0x0679_1AB4, 0x564];

/// What `.pcdata` begins with, and where the original's image size stands in it (after this, the
/// original file's BLAKE3 and its preferred address).
const MAGIC: [u8; 8] = *b"HUSTLER2";
const KEPT_IMAGE_SIZE: usize = 8 + 32 + 8;

#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn GetModuleHandleW(name: *const u16) -> *mut c_void;
}

/// Whether the program mapped at `base` was made from the supported build.
unsafe fn supported(base: usize) -> bool {
    let word = |at: usize| (at as *const u32).read_unaligned();
    let half = |at: usize| (at as *const u16).read_unaligned() as usize;
    if half(base) != 0x5A4D {
        return false;
    }
    let nt = base + word(base + 0x3C) as usize;
    if word(nt) != 0x4550 || word(nt + 8) != BUILD_TIME_STAMP {
        return false;
    }
    let first = nt + 0x18 + half(nt + 0x14);
    let section = (0..half(nt + 6).min(96)).map(|i| first + 40 * i).find(|&s| core::slice::from_raw_parts(s as *const u8, 8) == b".pcdata\0");
    let Some(section) = section else { return false };
    let kept = base + word(section + 12) as usize;
    word(section + 8) as usize >= KEPT_IMAGE_SIZE + 4
        && core::slice::from_raw_parts(kept as *const u8, 8) == MAGIC
        && word(kept + KEPT_IMAGE_SIZE) == BUILD_IMAGE_SIZE
}

/// The DLL's entry point (build.rs: `/ENTRY`).
#[no_mangle]
pub extern "system" fn truekeys_asi_main(_module: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    const DLL_PROCESS_ATTACH: u32 = 1;
    if reason == DLL_PROCESS_ATTACH {
        // SAFETY: the process's program, whose headers Windows has checked and mapped.
        let base = unsafe { GetModuleHandleW(core::ptr::null()) } as usize;
        if base != 0 && unsafe { supported(base) } {
            truekeys_host::hooks::set_own_program();
            // SAFETY: written once, before truekeys_start reads it, on the loading thread.
            unsafe { core::ptr::write_volatile(&raw mut TRUEKEYS_IMPORT_DIR, BUILD_IMPORT_DIR) };
            truekeys_start(base);
        }
    }
    1
}
