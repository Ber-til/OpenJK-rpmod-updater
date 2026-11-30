//! What 0.2's self-update leaves behind on Windows, where the running exe can't be overwritten: it
//! becomes `<name>.exe.old`, and the new one takes its name.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn old_path(exe: &Path) -> PathBuf {
    let mut name = exe.file_name().unwrap_or_default().to_os_string();
    name.push(".old");
    exe.with_file_name(name)
}

/// the old program removed, tried until it has closed
fn remove_old(exe: &Path) {
    let old = old_path(exe);
    for _ in 0..40 {
        if !old.exists() || fs::remove_file(&old).is_ok() {
            return;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
}

pub fn clean_up() {
    if let Ok(exe) = std::env::current_exe() {
        std::thread::spawn(move || remove_old(&exe));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_the_old_program() {
        let dir = std::env::temp_dir().join(format!("openjk-rpmod-updater-cleanup-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("OpenJK-rpmod-Updater.exe");
        let old = dir.join("OpenJK-rpmod-Updater.exe.old");
        fs::write(&exe, b"new").unwrap();
        fs::write(&old, b"old").unwrap();

        remove_old(&exe);
        assert!(!old.exists());
        assert_eq!(fs::read(&exe).unwrap(), b"new");
        fs::remove_dir_all(&dir).unwrap();
    }
}
