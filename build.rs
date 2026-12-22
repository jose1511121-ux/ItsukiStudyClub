use std::path::{Path, PathBuf};

/// Locate the newest `rc.exe` shipped with the Windows SDK so winres can embed
/// the icon and version info without requiring a Developer Command Prompt.
fn find_rc() -> Option<PathBuf> {
    let kits = Path::new(r"C:\Program Files (x86)\Windows Kits\10\bin");
    let mut best: Option<(u64, PathBuf)> = None;
    for entry in std::fs::read_dir(kits).ok()?.flatten() {
        let candidate = entry.path().join("x64").join("rc.exe");
        if candidate.is_file() {
            // "10.0.28000.0" -> 28000
            let ver: u64 = entry
                .file_name()
                .to_string_lossy()
                .split('.')
                .nth(2)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            if best.as_ref().map(|(v, _)| ver > *v).unwrap_or(true) {
                best = Some((ver, candidate));
            }
        }
    }
    best.map(|(_, p)| p)
}

fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        println!("cargo:rerun-if-changed=build.rs");

        if let Some(rc) = find_rc() {
            if let Some(dir) = rc.parent() {
                let mut parts = vec![dir.to_path_buf()];
                if let Some(old) = std::env::var_os("PATH") {
                    parts.extend(std::env::split_paths(&old));
                }
                if let Ok(joined) = std::env::join_paths(parts) {
                    // SAFETY: build scripts are single-threaded here.
                    unsafe { std::env::set_var("PATH", joined) };
                }
            }
        }

        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "Itsuki Study Club")
            .set("FileDescription", "Itsuki Study Club - Desktop")
            .set("CompanyName", "Itsuki Study Club")
            .set("LegalCopyright", "Itsuki Study Club")
            .set("OriginalFilename", "ItsukiStudyClub.exe")
            .set_version_info(winres::VersionInfo::PRODUCTVERSION, 0x0001_0006_0000_0000)
            .set_version_info(winres::VersionInfo::FILEVERSION, 0x0001_0006_0000_0000)
            .set_language(0x0409);
        if let Err(e) = res.compile() {
            println!("cargo:warning=winres: {e}");
        }
    }
}
