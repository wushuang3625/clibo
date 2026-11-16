#![cfg_attr(windows, windows_subsystem = "windows")]

fn main() {
    // The helper only reports its own PID and waits for the checker to read it.
    // No clipboard access, process enumeration, self-copying or network traffic.
    if let Err(error) = report_pid() {
        eprintln!("Launch probe: {error}");
        std::process::exit(1);
    }
}

fn report_pid() -> std::io::Result<()> {
    use std::time::{Duration, Instant};
    let report = std::env::args_os()
        .nth(1)
        .map(std::path::PathBuf::from)
        .unwrap_or(std::env::current_exe()?.with_file_name("launch-probe.report"));
    if report.exists() || report.with_extension("done").exists() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "probe report already exists",
        ));
    }
    let pending = report.with_extension("pending");
    std::fs::write(&pending, std::process::id().to_string())?;
    std::fs::rename(pending, &report)?;
    let deadline = Instant::now() + Duration::from_secs(15);
    while !report.with_extension("done").exists() {
        if Instant::now() >= deadline {
            return Err(std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "checker did not acknowledge the report",
            ));
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}
