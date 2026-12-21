use super::*;
use std::os::unix::{ffi::OsStrExt, fs::MetadataExt};
fn server_prefix(bytes: &[u8], default: &Path) -> PathBuf {
    bytes
        .split(|b| *b == 0)
        .find_map(|item| item.strip_prefix(b"WINEPREFIX="))
        .map(|s| PathBuf::from(std::ffi::OsStr::from_bytes(s)))
        .unwrap_or_else(|| default.to_owned())
}
fn active(path: &Path) -> Option<bool> {
    let wanted = path.canonicalize().ok()?;
    let uid = fs::metadata("/proc/self").ok()?.uid();
    let mut result = Some(false);
    for item in fs::read_dir("/proc").ok()?.flatten() {
        if !item.file_name().as_bytes().iter().all(u8::is_ascii_digit) {
            continue;
        }
        if !item.metadata().is_ok_and(|m| m.uid() == uid) {
            continue;
        }
        let dir = item.path();
        let Ok(comm) = fs::read_to_string(dir.join("comm")) else {
            continue;
        };
        if !matches!(comm.trim(), "wineserver" | "wineserver64" | "wineserver32") {
            continue;
        }
        let Ok(bytes) = fs::read(dir.join("environ")) else {
            result = None;
            continue;
        };
        if bytes.is_empty() {
            result = None;
            continue;
        }
        let p = server_prefix(&bytes, &home().join(".wine"));
        if p.canonicalize().ok().as_ref() == Some(&wanted) {
            return Some(true);
        }
    }
    result
}
pub fn monitor(a: &App) {
    let ui = a.as_weak();
    thread::spawn(move || {
        let version = Command::new("wine")
            .arg("--version")
            .output()
            .ok()
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned())
            .unwrap_or_else(|| tr("System Wine unavailable").into());
        let _ = ui.upgrade_in_event_loop(move |a| a.set_system_version(version.into()));
    });
    let ui = a.as_weak();
    thread::spawn(move || loop {
        let (send, recv) = std::sync::mpsc::channel();
        if ui
            .upgrade_in_event_loop(move |a| {
                let _ = send.send(a.get_prefix().to_string());
            })
            .is_err()
        {
            break;
        }
        let Ok(path) = recv.recv() else { break };
        let state = match active(Path::new(&path)) {
            Some(true) => 1,
            Some(false) => 0,
            None => -1,
        };
        if ui
            .upgrade_in_event_loop(move |a| {
                if a.get_prefix().as_str() == path {
                    a.set_checked_prefix(path.into());
                    a.set_server_state(state);
                }
            })
            .is_err()
        {
            break;
        }
        thread::sleep(Duration::from_secs(3));
    });
}
#[test]
fn server_paths() {
    let d = Path::new("/home/test/.wine");
    assert_eq!(server_prefix(b"HOME=/home/test\0", d), d);
    assert_eq!(
        server_prefix(b"OTHER=foo\0WINEPREFIX=/games/a b\0", d),
        Path::new("/games/a b")
    );
}
