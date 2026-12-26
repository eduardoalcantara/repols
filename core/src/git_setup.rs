//! Instala o git quando a autoinstalação pede. Os testes trocam o host.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Página que publica a edição portátil do Git for Windows.
pub const WINDOWS_INSTALL_PAGE: &str = "https://git-scm.com/install/windows";

pub trait Host {
    fn command_ok(&self, program: &str, args: &[&str]) -> bool;
    fn run(&self, program: &str, args: &[&str]) -> Result<(), String>;
    fn fetch_text(&self, url: &str) -> Result<String, String>;
    fn download(&self, url: &str, dest: &Path) -> Result<(), String>;
    fn extract_portable(&self, archive: &Path, dest: &Path) -> Result<(), String>;
    fn portable_dir(&self) -> PathBuf;
    fn known_git(&self) -> Option<PathBuf>;
}

pub struct SystemHost;

impl Host for SystemHost {
    fn command_ok(&self, program: &str, args: &[&str]) -> bool {
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|status| status.success())
    }

    fn run(&self, program: &str, args: &[&str]) -> Result<(), String> {
        let status = Command::new(program)
            .args(args)
            .stdin(Stdio::inherit())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .status()
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err(format!("{program} failed"))
        }
    }

    fn fetch_text(&self, url: &str) -> Result<String, String> {
        let output = curl_output(&["-fsSL", url])?;
        String::from_utf8(output).map_err(|error| error.to_string())
    }

    fn download(&self, url: &str, dest: &Path) -> Result<(), String> {
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        curl_output(&["-fL", "-o", &dest.display().to_string(), url]).map(|_| ())
    }

    fn extract_portable(&self, archive: &Path, dest: &Path) -> Result<(), String> {
        fs::create_dir_all(dest).map_err(|error| error.to_string())?;
        let dest_text = dest.display().to_string();
        let archive_text = archive.display().to_string();
        let name = archive
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if name.ends_with(".zip") {
            let status = Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-Command",
                    &format!("Expand-Archive -LiteralPath '{archive_text}' -DestinationPath '{dest_text}' -Force"),
                ])
                .status()
                .map_err(|error| error.to_string())?;
            if status.success() {
                return Ok(());
            }
            return Err("could not extract the portable git zip".to_string());
        }
        let output_flag = format!("-o{dest_text}");
        let status = Command::new(archive)
            .args(["-y", &output_flag])
            .stdin(Stdio::null())
            .status()
            .map_err(|error| error.to_string())?;
        if status.success() {
            Ok(())
        } else {
            Err("could not extract the portable git".to_string())
        }
    }

    fn portable_dir(&self) -> PathBuf {
        dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("repols")
            .join("git")
    }

    fn known_git(&self) -> Option<PathBuf> {
        known_git_paths()
            .into_iter()
            .find(|path| path.is_file())
    }
}

/// `git` no PATH, ou o executável já instalado fora do PATH.
pub fn locate_git() -> Option<PathBuf> {
    locate_git_with(&SystemHost)
}

pub fn locate_git_with(host: &dyn Host) -> Option<PathBuf> {
    if host.command_ok("git", &["--version"]) {
        return Some(PathBuf::from("git"));
    }
    if let Some(portable) = portable_git(&host.portable_dir()) {
        return Some(portable);
    }
    host.known_git()
}

pub fn git_on_path() -> bool {
    git_on_path_with(&SystemHost)
}

pub fn git_on_path_with(host: &dyn Host) -> bool {
    host.command_ok("git", &["--version"])
}

/// Instala o git e devolve o executável encontrado.
pub fn install_git() -> Result<PathBuf, String> {
    install_git_with(&SystemHost)
}

pub fn install_git_with(host: &dyn Host) -> Result<PathBuf, String> {
    if cfg!(windows) {
        install_windows(host)
    } else {
        install_linux(host)
    }
}

pub fn portable_git(dir: &Path) -> Option<PathBuf> {
    ["cmd/git.exe", "bin/git.exe", "mingw64/bin/git.exe", "cmd/git", "bin/git"]
        .into_iter()
        .map(|rel| dir.join(rel))
        .find(|path| path.is_file())
}

pub fn portable_url(page: &str, arm: bool) -> Option<String> {
    let needle = if arm { "arm64" } else { "64-bit" };
    let mut fallback = None;
    for href in hrefs(page) {
        let lower = href.to_ascii_lowercase();
        if !lower.contains("portable") {
            continue;
        }
        if arm && lower.contains("arm64") {
            return Some(absolutize(&href));
        }
        if !arm && (lower.contains("64-bit") || lower.contains("x64")) && !lower.contains("arm64") {
            return Some(absolutize(&href));
        }
        if fallback.is_none() && lower.contains(needle) {
            fallback = Some(absolutize(&href));
        }
        if fallback.is_none() {
            fallback = Some(absolutize(&href));
        }
    }
    fallback
}

fn install_windows(host: &dyn Host) -> Result<PathBuf, String> {
    if host.command_ok("winget", &["--version"]) {
        host.run("winget", &["install", "--id", "Git.Git", "-e", "--source", "winget"])?;
        return locate_after_install(host);
    }
    if host.command_ok("choco", &["--version"]) {
        host.run("choco", &["install", "git"])?;
        return locate_after_install(host);
    }
    install_portable(host)
}

fn install_linux(host: &dyn Host) -> Result<PathBuf, String> {
    if host.command_ok("apt-get", &["--version"]) {
        run_linux(host, "apt-get", &["install", "-y", "git"])?;
        return locate_after_install(host);
    }
    if host.command_ok("dnf", &["--version"]) {
        run_linux(host, "dnf", &["install", "-y", "git"])?;
        return locate_after_install(host);
    }
    if host.command_ok("pacman", &["--version"]) {
        run_linux(host, "pacman", &["-S", "--noconfirm", "git"])?;
        return locate_after_install(host);
    }
    Err("no package manager".to_string())
}

fn run_linux(host: &dyn Host, program: &str, args: &[&str]) -> Result<(), String> {
    if host.run(program, args).is_ok() {
        return Ok(());
    }
    let mut sudo = vec![program];
    sudo.extend_from_slice(args);
    host.run("sudo", &sudo)
}

fn install_portable(host: &dyn Host) -> Result<PathBuf, String> {
    let dir = host.portable_dir();
    if let Some(git) = portable_git(&dir) {
        return Ok(git);
    }
    let page = host.fetch_text(WINDOWS_INSTALL_PAGE)?;
    let arm = cfg!(target_arch = "aarch64");
    let url = portable_url(&page, arm).ok_or_else(|| "portable git link was not found".to_string())?;
    let name = url.rsplit('/').next().unwrap_or("PortableGit.exe");
    let archive = std::env::temp_dir().join(name);
    host.download(&url, &archive)?;
    host.extract_portable(&archive, &dir)?;
    let _ = fs::remove_file(&archive);
    portable_git(&dir).ok_or_else(|| "portable git.exe was not found".to_string())
}

fn locate_after_install(host: &dyn Host) -> Result<PathBuf, String> {
    locate_git_with(host).ok_or_else(|| "git was not found after the install".to_string())
}

fn known_git_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    if cfg!(windows) {
        if let Ok(program) = std::env::var("ProgramFiles") {
            paths.push(PathBuf::from(program).join("Git").join("cmd").join("git.exe"));
        }
        if let Ok(program) = std::env::var("ProgramFiles(x86)") {
            paths.push(PathBuf::from(program).join("Git").join("cmd").join("git.exe"));
        }
        if let Some(local) = dirs::data_local_dir() {
            paths.push(local.join("Programs").join("Git").join("cmd").join("git.exe"));
        }
    } else {
        paths.push(PathBuf::from("/usr/bin/git"));
        paths.push(PathBuf::from("/usr/local/bin/git"));
    }
    paths
}

fn hrefs(page: &str) -> Vec<String> {
    let mut found = Vec::new();
    let lower = page.to_ascii_lowercase();
    let mut rest = lower.as_str();
    let original = page;
    let mut offset = 0usize;
    while let Some(at) = rest.find("href=") {
        let start = offset + at + 5;
        let quote = original[start..].chars().next().unwrap_or(' ');
        if quote != '"' && quote != '\'' {
            offset = start;
            rest = &lower[offset.min(lower.len())..];
            continue;
        }
        let value_at = start + 1;
        if let Some(end) = original[value_at..].find(quote) {
            found.push(original[value_at..value_at + end].to_string());
            offset = value_at + end + 1;
            rest = &lower[offset.min(lower.len())..];
        } else {
            break;
        }
    }
    found
}

fn absolutize(href: &str) -> String {
    if href.starts_with("http://") || href.starts_with("https://") {
        href.to_string()
    } else if let Some(rest) = href.strip_prefix("//") {
        format!("https://{rest}")
    } else if href.starts_with('/') {
        format!("https://git-scm.com{href}")
    } else {
        format!("https://git-scm.com/{href}")
    }
}

fn curl_output(args: &[&str]) -> Result<Vec<u8>, String> {
    let output = Command::new("curl")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .map_err(|error| error.to_string())?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FAKE_DIR: AtomicUsize = AtomicUsize::new(0);

    struct Fake {
        winget: bool,
        choco: bool,
        apt: bool,
        dnf: bool,
        pacman: bool,
        page: String,
        calls: RefCell<Vec<String>>,
        dir: PathBuf,
    }

    impl Fake {
        fn windows() -> Self {
            Self {
                winget: false,
                choco: false,
                apt: false,
                dnf: false,
                pacman: false,
                page: r#"<a href="https://github.com/git-for-windows/git/releases/download/v2/PortableGit-2-64-bit.7z.exe">x64</a>
<a href="https://github.com/git-for-windows/git/releases/download/v2/PortableGit-2-arm64.7z.exe">arm</a>"#
                    .to_string(),
                calls: RefCell::new(Vec::new()),
                dir: std::env::temp_dir().join(format!(
                    "repols-git-{}-{}",
                    std::process::id(),
                    FAKE_DIR.fetch_add(1, Ordering::SeqCst)
                )),
            }
        }
    }

    impl Host for Fake {
        fn command_ok(&self, program: &str, _args: &[&str]) -> bool {
            match program {
                "git" => false,
                "winget" => self.winget,
                "choco" => self.choco,
                "apt-get" => self.apt,
                "dnf" => self.dnf,
                "pacman" => self.pacman,
                _ => false,
            }
        }

        fn run(&self, program: &str, args: &[&str]) -> Result<(), String> {
            self.calls.borrow_mut().push(format!("{program} {}", args.join(" ")));
            Ok(())
        }

        fn fetch_text(&self, url: &str) -> Result<String, String> {
            self.calls.borrow_mut().push(format!("fetch {url}"));
            Ok(self.page.clone())
        }

        fn download(&self, url: &str, dest: &Path) -> Result<(), String> {
            self.calls.borrow_mut().push(format!("download {url}"));
            fs::write(dest, b"archive").map_err(|error| error.to_string())
        }

        fn extract_portable(&self, _archive: &Path, dest: &Path) -> Result<(), String> {
            self.calls.borrow_mut().push("Portable extract".to_string());
            fs::create_dir_all(dest.join("cmd")).map_err(|error| error.to_string())?;
            fs::write(dest.join("cmd").join("git.exe"), b"git").map_err(|error| error.to_string())?;
            Ok(())
        }

        fn portable_dir(&self) -> PathBuf {
            self.dir.clone()
        }

        fn known_git(&self) -> Option<PathBuf> {
            if self.calls.borrow().iter().any(|call| {
                call.starts_with("winget ") || call.starts_with("choco ") || call.contains("apt-get") || call.contains("dnf") || call.contains("pacman")
            }) {
                Some(PathBuf::from(if cfg!(windows) { r"C:\Program Files\Git\cmd\git.exe" } else { "/usr/bin/git" }))
            } else {
                portable_git(&self.dir)
            }
        }
    }

    #[test]
    fn portable_url_reads_the_page_and_picks_the_architecture() {
        let page = Fake::windows().page;
        let x64 = portable_url(&page, false).unwrap();
        assert!(x64.contains("64-bit"));
        assert!(!x64.contains("arm64"));
        let arm = portable_url(&page, true).unwrap();
        assert!(arm.contains("arm64"));
    }

    #[test]
    fn windows_uses_winget_then_choco_then_portable() {
        if !cfg!(windows) {
            return;
        }
        let mut host = Fake::windows();
        host.winget = true;
        install_git_with(&host).unwrap();
        assert!(host.calls.borrow().iter().any(|call| call.contains("winget install --id Git.Git -e --source winget")));

        let mut host = Fake::windows();
        host.choco = true;
        install_git_with(&host).unwrap();
        assert!(host.calls.borrow().iter().any(|call| call.starts_with("choco install git")));
        assert!(!host.calls.borrow().iter().any(|call| call.contains("winget")));

        let host = Fake::windows();
        let git = install_git_with(&host).unwrap();
        assert!(git.ends_with("git.exe"));
        assert!(host.calls.borrow().iter().any(|call| call.contains(WINDOWS_INSTALL_PAGE)));
        let _ = fs::remove_dir_all(&host.dir);
    }

    #[test]
    fn portable_folder_already_complete_is_not_downloaded_again() {
        if !cfg!(windows) {
            return;
        }
        let host = Fake::windows();
        fs::create_dir_all(host.dir.join("cmd")).unwrap();
        fs::write(host.dir.join("cmd").join("git.exe"), b"git").unwrap();
        let git = install_git_with(&host).unwrap();
        assert!(git.ends_with("git.exe"));
        assert!(!host.calls.borrow().iter().any(|call| call.starts_with("fetch") || call.starts_with("download")));
        let _ = fs::remove_dir_all(&host.dir);
    }

    #[test]
    fn linux_tries_apt_then_dnf_then_pacman() {
        if cfg!(windows) {
            return;
        }
        let mut host = Fake::windows();
        host.apt = true;
        install_git_with(&host).unwrap();
        assert!(host.calls.borrow().iter().any(|call| call.contains("apt-get")));

        let mut host = Fake::windows();
        host.dnf = true;
        install_git_with(&host).unwrap();
        assert!(host.calls.borrow().iter().any(|call| call.contains("dnf")));

        let mut host = Fake::windows();
        host.pacman = true;
        install_git_with(&host).unwrap();
        assert!(host.calls.borrow().iter().any(|call| call.contains("pacman")));
    }
}
