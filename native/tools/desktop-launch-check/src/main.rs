#[cfg(windows)]
#[path = "../../../src/launcher/windows/desktop.rs"]
mod desktop;

#[cfg(windows)]
fn main() {
    if let Err(error) = verify::run() {
        eprintln!("Desktop launch check failed: {error}");
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {
    eprintln!("This check requires an interactive Windows desktop.");
    std::process::exit(1);
}

#[cfg(windows)]
mod verify {
    use std::{
        path::Path,
        time::{Duration, Instant},
    };
    use windows::{
        core::{Interface, HSTRING},
        Win32::System::Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
            COINIT_APARTMENTTHREADED,
        },
        Win32::UI::Shell::{IShellLinkW, ShellLink},
    };
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE, WAIT_OBJECT_0},
        System::{
            Diagnostics::ToolHelp::*,
            Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
        },
    };

    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe { CoUninitialize() };
        }
    }

    fn parent_of(pid: u32) -> Result<u32, Box<dyn std::error::Error>> {
        unsafe {
            let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snapshot == INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error().into());
            }
            let mut entry: PROCESSENTRY32W = std::mem::zeroed();
            entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut found = Process32FirstW(snapshot, &mut entry);
            let mut parent = None;
            while found != 0 {
                if entry.th32ProcessID == pid {
                    parent = Some(entry.th32ParentProcessID);
                    break;
                }
                found = Process32NextW(snapshot, &mut entry);
            }
            CloseHandle(snapshot);
            parent.ok_or_else(|| "probe process not found".into())
        }
    }

    fn check(target: &Path, report: &Path) -> Result<(), Box<dyn std::error::Error>> {
        if report.exists() || report.with_extension("done").exists() {
            return Err(format!("Previous probe report exists: {}", report.display()).into());
        }
        super::desktop::open(target.to_str().ok_or("target is not valid Unicode")?)?;
        let deadline = Instant::now() + Duration::from_secs(10);
        while !report.exists() {
            if Instant::now() >= deadline {
                return Err("launch did not produce a probe report; check security-software alerts".into());
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let pid: u32 = std::fs::read_to_string(report)?.trim().parse()?;
        let parent = parent_of(pid);
        // Always release the helper after collecting its parent, even on failure.
        std::fs::write(report.with_extension("done"), b"done")?;
        unsafe {
            let child = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
            if !child.is_null() {
                let waited = WaitForSingleObject(child, 5000);
                CloseHandle(child);
                if waited != WAIT_OBJECT_0 {
                    return Err("probe did not exit".into());
                }
            }
        }
        let parent = parent?;
        println!(
            "PASS {}: probe PID {pid}, parent PID {parent}",
            target.display()
        );
        std::fs::remove_file(report)?;
        std::fs::remove_file(report.with_extension("done"))?;
        Ok(())
    }

    pub fn run() -> Result<(), Box<dyn std::error::Error>> {
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        }
        let _apartment = Apartment;
        let probe = std::env::current_exe()?.with_file_name("clibo-launch-probe.exe");
        if !probe.is_file() {
            return Err("Build both checker and probe binaries first".into());
        }
        check(&probe, &probe.with_file_name("launch-probe.report"))?;
        let dir = tempfile::Builder::new()
            .prefix("Clibo 桌面验证 ")
            .tempdir()?;
        let report = dir.path().join("probe.report");
        let shortcut = dir.path().join("测试 空格.lnk");
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(probe.as_os_str()))?;
            link.SetArguments(&HSTRING::from(format!("\"{}\"", report.display())))?;
            link.cast::<IPersistFile>()?
                .Save(&HSTRING::from(shortcut.as_os_str()), true)?;
        }
        check(&shortcut, &report)
    }
}
