//! The plugin source template of an ASI project.

use crate::error::Result;
use std::fs;

/// The `lib_rs` file of the asi project template.
pub(super) fn asi_lib_rs(clean_name: &str) -> String {
    format!(
        r#"//! {clean_name} — Crimson Desert ASI Plugin
//!
//! Created with Pailune Modding SDK.

use std::fs::OpenOptions;
use std::io::Write;
use std::sync::Once;
use std::thread;
use std::time::Duration;
use windows_sys::Win32::Foundation::{{BOOL, HINSTANCE, TRUE}};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleA;
use windows_sys::Win32::System::Memory::{{VirtualProtect, PAGE_EXECUTE_READWRITE}};
use windows_sys::Win32::System::SystemServices::{{DLL_PROCESS_ATTACH, DLL_PROCESS_DETACH, IMAGE_DOS_HEADER, IMAGE_NT_HEADERS64}};

static INIT: Once = Once::new();

/// Logs a message to `{clean_name}.log` in the game directory.
pub fn log(msg: &str) {{
    if let Ok(mut f) = OpenOptions::new()
        .create(true)
        .append(true)
        .open("{clean_name}.log")
    {{
        let _ = writeln!(f, "[{clean_name}] {{msg}}");
    }}
}}

/// Scans the main executable module for an IDA-style byte pattern (e.g. "48 89 5C 24 ? 48 89 74").
pub unsafe fn find_pattern(pattern: &str) -> Option<usize> {{
    let module = GetModuleHandleA(std::ptr::null());
    if module == 0 {{
        return None;
    }}
    let base = module as *const u8;
    let dos = base as *const IMAGE_DOS_HEADER;
    let nt = base.add((*dos).e_lfanew as usize) as *const IMAGE_NT_HEADERS64;
    let size = (*nt).OptionalHeader.SizeOfImage as usize;

    let tokens: Vec<&str> = pattern.split_whitespace().collect();
    let mut pat = Vec::new();
    let mut mask = Vec::new();
    for token in tokens {{
        if token == "?" || token == "??" {{
            pat.push(0u8);
            mask.push(false);
        }} else if let Ok(b) = u8::from_str_radix(token, 16) {{
            pat.push(b);
            mask.push(true);
        }}
    }}
    if pat.is_empty() || pat.len() > size {{
        return None;
    }}
    for i in 0..(size - pat.len()) {{
        let mut matches = true;
        for (j, (&byte, &chk)) in pat.iter().zip(&mask).enumerate() {{
            if chk && *base.add(i + j) != byte {{
                matches = false;
                break;
            }}
        }}
        if matches {{
            return Some(base as usize + i);
        }}
    }}
    None
}}

/// Changes memory protection to PAGE_EXECUTE_READWRITE and applies an inline patch.
pub unsafe fn patch_memory(addr: usize, bytes: &[u8]) -> Result<(), u32> {{
    let mut old_protect = 0;
    if VirtualProtect(
        addr as *const std::ffi::c_void,
        bytes.len(),
        PAGE_EXECUTE_READWRITE,
        &mut old_protect,
    ) == 0
    {{
        return Err(windows_sys::Win32::Foundation::GetLastError());
    }}
    std::ptr::copy_nonoverlapping(bytes.as_ptr(), addr as *mut u8, bytes.len());
    let mut dummy = 0;
    VirtualProtect(
        addr as *const std::ffi::c_void,
        bytes.len(),
        old_protect,
        &mut dummy,
    );
    Ok(())
}}

/// Background worker thread for initialization.
fn plugin_main() {{
    log("Plugin attached to process");
    thread::sleep(Duration::from_millis(500));
    log("Ready.");
}}

/// Windows DLL entry point.
#[unsafe(no_mangle)]
pub extern "system" fn DllMain(
    _hinst_dll: HINSTANCE,
    fdw_reason: u32,
    _lpv_reserved: *mut std::ffi::c_void,
) -> BOOL {{
    match fdw_reason {{
        DLL_PROCESS_ATTACH => {{
            INIT.call_once(|| {{
                thread::spawn(plugin_main);
            }});
            TRUE
        }}
        DLL_PROCESS_DETACH => {{
            log("Plugin detached");
            TRUE
        }}
        _ => TRUE,
    }}
}}
"#
    )
}
