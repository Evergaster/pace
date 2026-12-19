use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::thread;

use rune::Waker;

pub const REPO: &str = "fahadshahbaz/pace";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub html_url: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate,
    Available(ReleaseInfo),
    Unavailable(String),
}

pub type UpdateSlot = Arc<Mutex<Option<UpdateStatus>>>;

fn parse_semver(s: &str) -> Option<(u64, u64, u64)> {
    let trimmed = s.trim().trim_start_matches('v').trim_start_matches('V');
    let core = trimmed.split(['-', '+']).next()?;
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

pub fn is_newer_version(latest: &str, current: &str) -> bool {
    match (parse_semver(latest), parse_semver(current)) {
        (Some(l), Some(c)) => l > c,
        _ => false,
    }
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let start = json.find(&needle)?;
    let after_key = json.get(start + needle.len()..)?;
    let colon = after_key.find(':')?;
    let after_colon = after_key.get(colon + 1..)?.trim_start();
    let rest = after_colon.strip_prefix('"')?;

    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('/') => out.push('/'),
                Some(other) => out.push(other),
                None => return None,
            },
            other => out.push(other),
        }
    }
    None
}

pub fn parse_latest_release(json: &str) -> Option<ReleaseInfo> {
    let tag = extract_json_string(json, "tag_name")?;
    let version = tag.trim().trim_start_matches('v').to_owned();
    if version.is_empty() {
        return None;
    }
    let html_url = extract_json_string(json, "html_url")
        .filter(|u| u.starts_with("https://"))
        .unwrap_or_else(|| format!("https://github.com/{REPO}/releases/tag/{tag}"));
    Some(ReleaseInfo {
        version,
        tag,
        html_url,
    })
}

pub fn check_latest_release() -> Result<ReleaseInfo, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let ua = format!("pace/{CURRENT_VERSION}");
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "5",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &format!("User-Agent: {ua}"),
            &url,
        ])
        .output()
        .map_err(|_| "curl not available".to_owned())?;

    if !out.status.success() {
        return Err("could not reach GitHub releases".to_owned());
    }
    let body = String::from_utf8_lossy(&out.stdout);
    parse_latest_release(&body).ok_or_else(|| "invalid release response".to_owned())
}

pub fn spawn_update_check(slot: UpdateSlot, waker: Option<Waker>) {
    thread::spawn(move || {
        let status = match check_latest_release() {
            Ok(info) if is_newer_version(&info.version, CURRENT_VERSION) => {
                UpdateStatus::Available(info)
            }
            Ok(_) => UpdateStatus::UpToDate,
            Err(msg) => UpdateStatus::Unavailable(msg),
        };
        if let Ok(mut guard) = slot.lock() {
            *guard = Some(status);
        }
        if let Some(w) = waker {
            w();
        }
    });
}

pub fn open_url(url: &str) {
    if !url.starts_with("https://") {
        return;
    }
    let _ = Command::new("xdg-open").arg(url).spawn();
}

pub fn copy_to_clipboard(text: &str) -> bool {
    let tools: &[(&str, &[&str])] = &[
        ("wl-copy", &[]),
        ("xclip", &["-selection", "clipboard"]),
        ("xsel", &["--clipboard", "--input"]),
    ];
    for (bin, args) in tools {
        let Ok(mut child) = Command::new(bin)
            .args(*args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        else {
            continue;
        };
        if let Some(mut stdin) = child.stdin.take() {
            use std::io::Write;
            let _ = stdin.write_all(text.as_bytes());
        }
        if child.wait().is_ok_and(|s| s.success()) {
            return true;
        }
    }
    false
}

fn linux_arch() -> Result<&'static str, String> {
    match env::consts::ARCH {
        "x86_64" => Ok("x86_64"),
        "aarch64" => Ok("aarch64"),
        other => Err(format!("unsupported architecture: {other}")),
    }
}

fn is_dir_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".pace-write-check-{}", std::process::id()));
    match fs::write(&probe, b"") {
        Ok(()) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn expected_sha256(sums: &str, asset: &str) -> Option<String> {
    for line in sums.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == asset && hash.len() == 64 {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

fn compute_sha256(path: &Path) -> Result<String, String> {
    let out = Command::new("sha256sum")
        .arg(path)
        .output()
        .map_err(|_| "sha256sum not found".to_owned())?;
    if !out.status.success() {
        return Err("failed to compute sha256 checksum".to_owned());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    text.split_whitespace()
        .next()
        .map(|h| h.to_ascii_lowercase())
        .ok_or_else(|| "empty sha256sum output".to_owned())
}

fn install_data_asset(src: &Path, dst: &Path) {
    if !src.exists() {
        return;
    }
    if let Some(parent) = dst.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::copy(src, dst);
}

pub fn run_cli_update() -> Result<(), String> {
    if !cfg!(target_os = "linux") {
        return Err("`pace update` is currently supported on Linux only".to_owned());
    }

    let arch = linux_arch()?;
    println!("Checking for updates (current: v{CURRENT_VERSION})...");
    let release = check_latest_release()?;

    if !is_newer_version(&release.version, CURRENT_VERSION) {
        println!("Pace is already up to date (v{CURRENT_VERSION}).");
        return Ok(());
    }

    let exe_path = env::current_exe().map_err(|e| format!("cannot locate current binary: {e}"))?;
    let exe_dir = exe_path
        .parent()
        .ok_or_else(|| "cannot determine install directory".to_owned())?;

    if !is_dir_writable(exe_dir) {
        return Err(format!(
            "v{} is available, but {} is not writable by your user.\nUpdate using your package manager or download from {}",
            release.version,
            exe_path.display(),
            release.html_url
        ));
    }

    let asset = format!("pace-linux-{arch}.tar.gz");
    let base_url = format!(
        "https://github.com/{REPO}/releases/download/{}",
        release.tag
    );

    let tmp_dir = env::temp_dir().join(format!("pace-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| format!("cannot create temp dir: {e}"))?;

    let result = (|| {
        let archive = tmp_dir.join(&asset);
        let sums_path = tmp_dir.join("SHA256SUMS");

        println!("Downloading Pace {} ({asset})...", release.tag);
        let dl_archive = Command::new("curl")
            .args(["-fsSL", &format!("{base_url}/{asset}"), "-o"])
            .arg(&archive)
            .status()
            .map_err(|_| "curl not available".to_owned())?;
        if !dl_archive.success() {
            return Err("failed to download release archive".to_owned());
        }

        let dl_sums = Command::new("curl")
            .args(["-fsSL", &format!("{base_url}/SHA256SUMS"), "-o"])
            .arg(&sums_path)
            .status()
            .map_err(|_| "curl not available".to_owned())?;
        if !dl_sums.success() {
            return Err("failed to download SHA256SUMS".to_owned());
        }

        let sums = fs::read_to_string(&sums_path)
            .map_err(|e| format!("failed to read SHA256SUMS: {e}"))?;
        let expected = expected_sha256(&sums, &asset)
            .ok_or_else(|| format!("checksum entry for {asset} not found"))?;
        let actual = compute_sha256(&archive)?;
        if expected != actual {
            return Err("SHA-256 checksum mismatch — aborting update".to_owned());
        }

        let untar = Command::new("tar")
            .args(["-xzf"])
            .arg(&archive)
            .arg("-C")
            .arg(&tmp_dir)
            .status()
            .map_err(|_| "tar not available".to_owned())?;
        if !untar.success() {
            return Err("failed to extract release archive".to_owned());
        }

        let new_bin = tmp_dir.join("pace");
        if !new_bin.exists() {
            return Err("extracted archive did not contain 'pace' binary".to_owned());
        }

        let staged = exe_dir.join(format!(".pace.new.{}", std::process::id()));
        fs::copy(&new_bin, &staged).map_err(|e| format!("failed to stage new binary: {e}"))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&staged, fs::Permissions::from_mode(0o755));
        }

        fs::rename(&staged, &exe_path).map_err(|e| {
            let _ = fs::remove_file(&staged);
            format!("failed to replace {}: {e}", exe_path.display())
        })?;

        let data_dir = env::var_os("XDG_DATA_HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
        if let Some(data) = data_dir {
            install_data_asset(
                &tmp_dir.join("pace.desktop"),
                &data.join("applications/pace.desktop"),
            );
            install_data_asset(
                &tmp_dir.join("pace.png"),
                &data.join("icons/hicolor/256x256/apps/pace.png"),
            );
        }

        println!(
            "Updated Pace to {} ({}). Restart Pace to see what's new.",
            release.tag,
            exe_path.display()
        );
        Ok(())
    })();

    let _ = fs::remove_dir_all(&tmp_dir);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_newer_version_should_compare_semver() {
        assert!(is_newer_version("v0.2.0", "0.1.0"));
        assert!(is_newer_version("0.1.1", "0.1.0"));
        assert!(is_newer_version("1.0.0", "0.9.9"));
        assert!(!is_newer_version("0.1.0", "0.1.0"));
        assert!(!is_newer_version("v0.0.9", "0.1.0"));
    }

    #[test]
    fn parse_latest_release_should_extract_tag_and_url() {
        let json = r#"{
            "tag_name": "v0.2.0",
            "html_url": "https://github.com/fahadshahbaz/pace/releases/tag/v0.2.0",
            "draft": false
        }"#;
        let info = parse_latest_release(json).expect("valid release JSON");
        assert_eq!(info.tag, "v0.2.0");
        assert_eq!(info.version, "0.2.0");
        assert_eq!(
            info.html_url,
            "https://github.com/fahadshahbaz/pace/releases/tag/v0.2.0"
        );
    }

    #[test]
    fn expected_sha256_should_find_matching_asset() {
        let sums = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  pace-linux-x86_64.tar.gz\n";
        assert_eq!(
            expected_sha256(sums, "pace-linux-x86_64.tar.gz").as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );
        assert!(expected_sha256(sums, "other.tar.gz").is_none());
    }
}
