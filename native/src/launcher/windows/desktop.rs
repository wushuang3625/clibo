//! Open ordinary launcher targets through the documented Windows shell API.
//!
//! This deliberately avoids driving Explorer through `IShellDispatch2`. The
//! COM automation path can be held up by an Explorer extension or security
//! filter. `ShellExecuteW` keeps normal file association and URL handling
//! without adding the extra Explorer automation boundary.

use std::ptr::null_mut;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

pub(super) fn open(target: &str) -> Result<(), String> {
    if target.contains('\0') {
        return Err("目标包含无效字符".into());
    }

    let verb: Vec<u16> = "open".encode_utf16().chain(Some(0)).collect();
    let target: Vec<u16> = target.encode_utf16().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    } as isize;

    if result <= 32 {
        Err(format!(
            "无法打开该入口（系统错误 {result}），请检查目标或默认应用"
        ))
    } else {
        Ok(())
    }
}
