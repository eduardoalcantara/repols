//! Copia um executável solto para a pasta de config e coloca essa pasta no PATH do usuário.
//!
//! Um binário dentro do código-fonte do repols não se instala: o `cargo` do autor
//! também não tem `repols.json` ao lado.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::config::Config;
use crate::template::{self, Download};
use crate::text::{self, en, pt_br};

const CONFIG_FILE: &str = "repols.json";
const PROFILE_START: &str = "# repols user path start";
const PROFILE_END: &str = "# repols user path end";

/// Instala quando o executável em uso não tem `repols.json` na mesma pasta.
/// O binário do `target/` deste repositório não entra aqui.
pub fn install_if_loose() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    if !loose_exe(&exe) {
        return Ok(());
    }
    let install_dir = config_install_dir().ok_or_else(|| {
        both(
            &en::could_not_copy("the config folder was not found"),
            &pt_br::could_not_copy("a pasta de configuração não foi encontrada"),
        )
    })?;
    if !can_edit_user_path(&install_dir)? {
        return Err(denied_message());
    }
    let added = add_user_path(&install_dir)?;
    fs::create_dir_all(&install_dir).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    let dest = install_dir.join(exe_name(&exe));
    if !same_file(&exe, &dest) {
        fs::copy(&exe, &dest).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    }
    say(&en::copied_to(&dest.display().to_string()), &pt_br::copied_to(&dest.display().to_string()));
    let config_path = install_dir.join(CONFIG_FILE);
    if !config_path.is_file() {
        Config::default().save()?;
        say(&en::config_created(&config_path.display().to_string()), &pt_br::config_created(&config_path.display().to_string()));
    }
    if added {
        say(en::NEW_TERMINAL, pt_br::NEW_TERMINAL);
    }
    offer_template();
    Ok(())
}

fn offer_template() {
    let config = Config::load().unwrap_or_default();
    if template::locate(&config).is_some() || config.template.is_some() {
        return;
    }
    match template::download_into(&template::default_dir()) {
        Download::Present => {}
        Download::Cloned => {
            let path = template::default_dir().display().to_string();
            say(&en::template_downloaded(&path), &pt_br::template_downloaded(&path));
        }
        Download::NoGit => {
            say(en::NO_GIT_TEMPLATES, pt_br::NO_GIT_TEMPLATES);
            say(en::TEMPLATE_TRY_LATER, pt_br::TEMPLATE_TRY_LATER);
        }
        Download::Failed(error) => {
            say(&en::template_download_failed(&error), &pt_br::template_download_failed(&error));
            say(en::TEMPLATE_TRY_LATER, pt_br::TEMPLATE_TRY_LATER);
        }
    }
}

/// `true` quando este executável deve se instalar.
pub(crate) fn loose_exe(exe: &Path) -> bool {
    if repols_source(exe) {
        return false;
    }
    match exe.parent() {
        Some(dir) => !dir.join(CONFIG_FILE).is_file(),
        None => false,
    }
}

fn repols_source(exe: &Path) -> bool {
    let mut dir = exe.parent();
    while let Some(current) = dir {
        let cargo = current.join("Cargo.toml");
        if cargo.is_file() {
            if let Ok(text) = fs::read_to_string(&cargo) {
                if text.lines().any(|line| line.trim() == "name = \"repols\"") {
                    return true;
                }
            }
        }
        dir = current.parent();
    }
    false
}

fn exe_name(exe: &Path) -> std::ffi::OsString {
    exe.file_name().map(|name| name.to_os_string()).unwrap_or_else(|| {
        if cfg!(windows) {
            "repols.exe".into()
        } else {
            "repols".into()
        }
    })
}

fn config_install_dir() -> Option<PathBuf> {
    Some(dirs::config_dir()?.join("repols"))
}

fn same_file(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn say(en: &str, pt: &str) {
    println!("{}", both(en, pt));
}

fn both(en: &str, pt: &str) -> String {
    format!("{en} / {pt}")
}

fn denied_message() -> String {
    if cfg!(windows) {
        both(en::PATH_DENIED_WINDOWS, pt_br::PATH_DENIED_WINDOWS)
    } else {
        both(en::PATH_DENIED_LINUX, pt_br::PATH_DENIED_LINUX)
    }
}

fn can_edit_user_path(install_dir: &Path) -> Result<bool, String> {
    if cfg!(windows) {
        can_edit_windows_path(install_dir)
    } else {
        Ok(can_edit_profile())
    }
}

fn add_user_path(install_dir: &Path) -> Result<bool, String> {
    if cfg!(windows) {
        add_windows_path(install_dir)
    } else {
        add_profile_path(install_dir)
    }
}

/// `true` quando a pasta já está no PATH persistente do usuário.
pub(crate) fn user_path_contains(dir: &Path) -> bool {
    if cfg!(windows) {
        windows_user_path_contains(dir)
    } else {
        profile_contains(dir)
    }
}

/// Acrescenta a pasta no PATH do usuário. `Ok(true)` quando acrescentou, `Ok(false)` quando já estava.
/// `Err` quando a gravação foi recusada.
pub(crate) fn ensure_user_path(dir: &Path) -> Result<bool, String> {
    add_user_path(dir)
}

fn can_edit_profile() -> bool {
    let Some(profile) = profile_path() else {
        return false;
    };
    if profile.exists() {
        return OpenOptions::new().append(true).open(&profile).is_ok();
    }
    let Some(parent) = profile.parent() else {
        return false;
    };
    if !parent.is_dir() {
        return false;
    }
    let probe = parent.join(".repols-path-probe");
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => fs::remove_file(&probe).is_ok(),
        Err(_) => false,
    }
}

fn profile_path() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join(".profile"))
}

fn add_profile_path(install_dir: &Path) -> Result<bool, String> {
    let Some(profile) = profile_path() else {
        return Err(denied_message());
    };
    let existing = if profile.is_file() {
        fs::read_to_string(&profile).map_err(|_| denied_message())?
    } else {
        String::new()
    };
    let dir = install_dir.display().to_string();
    let Some(next) = profile_with_dir(&existing, &dir) else {
        return Ok(false);
    };
    fs::write(&profile, next).map_err(|_| denied_message())?;
    Ok(true)
}

/// `None` quando a pasta já está no arquivo.
pub(crate) fn profile_with_dir(existing: &str, dir: &str) -> Option<String> {
    let export = format!("export PATH=\"{dir}:$PATH\"");
    if existing.lines().any(|line| line.trim() == export) {
        return None;
    }
    let mut text = existing.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(PROFILE_START);
    text.push('\n');
    text.push_str(&export);
    text.push('\n');
    text.push_str(PROFILE_END);
    text.push('\n');
    Some(text)
}

fn windows_user_path_contains(dir: &Path) -> bool {
    let script = r#"
$ErrorActionPreference = 'Stop'
$dir = $env:REPOLS_INSTALL_DIR
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $cur) { $cur = '' }
$norm = $dir.TrimEnd('\')
foreach ($entry in ($cur -split ';')) {
  if ($entry -and ($entry.TrimEnd('\').Equals($norm, [System.StringComparison]::OrdinalIgnoreCase))) {
    Write-Output 'PRESENT'
    exit 0
  }
}
Write-Output 'ABSENT'
"#;
    let output = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", "-"])
        .env("REPOLS_INSTALL_DIR", dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            if let Some(stdin) = child.stdin.as_mut() {
                stdin.write_all(script.as_bytes())?;
            }
            child.wait_with_output()
        });
    match output {
        Ok(output) if output.status.success() => {
            String::from_utf8_lossy(&output.stdout).lines().any(|line| line.trim() == "PRESENT")
        }
        _ => false,
    }
}

fn profile_contains(dir: &Path) -> bool {
    let Some(profile) = profile_path() else {
        return false;
    };
    let Ok(existing) = fs::read_to_string(&profile) else {
        return false;
    };
    let export = format!("export PATH=\"{}:$PATH\"", dir.display());
    existing.lines().any(|line| line.trim() == export)
}

fn can_edit_windows_path(install_dir: &Path) -> Result<bool, String> {
    match windows_path_script(install_dir, false)? {
        WindowsPath::Denied => Ok(false),
        WindowsPath::Present | WindowsPath::Added => Ok(true),
    }
}

fn add_windows_path(install_dir: &Path) -> Result<bool, String> {
    match windows_path_script(install_dir, true)? {
        WindowsPath::Denied => Err(denied_message()),
        WindowsPath::Present => Ok(false),
        WindowsPath::Added => Ok(true),
    }
}

enum WindowsPath {
    Denied,
    Present,
    Added,
}

fn windows_path_script(install_dir: &Path, write: bool) -> Result<WindowsPath, String> {
    let write_flag = if write { "1" } else { "0" };
    let script = r#"
$ErrorActionPreference = 'Stop'
$dir = $env:REPOLS_INSTALL_DIR
$write = $env:REPOLS_PATH_WRITE
try {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
} catch {
  Write-Output 'DENIED'
  exit 0
}
if (-not $key) {
  Write-Output 'DENIED'
  exit 0
}
$key.Close()
if ($write -ne '1') {
  Write-Output 'PRESENT'
  exit 0
}
try {
  $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
  if (-not $cur) { $cur = '' }
  $norm = $dir.TrimEnd('\')
  foreach ($entry in ($cur -split ';')) {
    if ($entry -and ($entry.TrimEnd('\').Equals($norm, [System.StringComparison]::OrdinalIgnoreCase))) {
      Write-Output 'PRESENT'
      exit 0
    }
  }
  if ($cur -and -not $cur.EndsWith(';')) { $cur = $cur + ';' }
  [Environment]::SetEnvironmentVariable('Path', ($cur + $dir), 'User')
  Write-Output 'ADDED'
} catch {
  Write-Output 'DENIED'
}
"#;
    let output = Command::new("powershell")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", "-"])
        .env("REPOLS_INSTALL_DIR", install_dir)
        .env("REPOLS_PATH_WRITE", write_flag)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            if let Some(stdin) = child.stdin.as_mut() {
                stdin.write_all(script.as_bytes())?;
            }
            child.wait_with_output()
        });
    let output = match output {
        Ok(output) => output,
        Err(_) => return Ok(WindowsPath::Denied),
    };
    if !output.status.success() {
        return Ok(WindowsPath::Denied);
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let token = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("");
    Ok(match token {
        "ADDED" => WindowsPath::Added,
        "PRESENT" => WindowsPath::Present,
        _ => WindowsPath::Denied,
    })
}

/// Baixa o template padrão quando `repols template` não acha a pasta.
/// `false` quando avisou e o comando deve parar.
pub fn prepare_template() -> Result<bool, String> {
    let config = Config::load()?;
    if template::locate(&config).is_some() || config.template.is_some() {
        return Ok(true);
    }
    match template::download_into(&template::default_dir()) {
        Download::Present => Ok(true),
        Download::Cloned => {
            let path = template::default_dir().display().to_string();
            println!("{}", text::template_downloaded(&path));
            Ok(true)
        }
        Download::NoGit => {
            println!("{}", text::no_git_templates());
            println!("{}", text::template_try_later());
            Ok(false)
        }
        Download::Failed(error) => {
            println!("{}", text::template_download_failed(&error));
            println!("{}", text::template_try_later());
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loose_exe_installs_and_a_source_build_does_not() {
        let root = tempfile::tempdir().unwrap();
        let loose = root.path().join("Downloads");
        fs::create_dir_all(&loose).unwrap();
        let loose_exe = loose.join("repols.exe");
        fs::write(&loose_exe, b"exe").unwrap();
        assert!(loose_exe.is_file());
        assert!(super::loose_exe(&loose_exe));

        fs::write(loose.join(CONFIG_FILE), b"{}").unwrap();
        assert!(!super::loose_exe(&loose_exe));

        let source = root.path().join("core");
        fs::create_dir_all(source.join("target").join("release")).unwrap();
        fs::write(source.join("Cargo.toml"), "name = \"repols\"\n").unwrap();
        let built = source.join("target").join("release").join("repols.exe");
        fs::write(&built, b"exe").unwrap();
        assert!(!super::loose_exe(&built));
    }

    #[test]
    fn profile_gains_the_directory_once() {
        let first = profile_with_dir("", r"C:\Users\ana\AppData\Roaming\repols").unwrap();
        assert!(first.contains(PROFILE_START));
        assert!(first.contains("export PATH=\"C:\\Users\\ana\\AppData\\Roaming\\repols:$PATH\""));
        assert!(profile_with_dir(&first, r"C:\Users\ana\AppData\Roaming\repols").is_none());
    }
}
