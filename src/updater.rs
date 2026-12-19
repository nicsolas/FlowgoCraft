use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::process::Command;

pub use crate::CURRENT_VERSION;
const RELEASES_API_URL: &str = "https://api.github.com/repos/nicsolas/FlowgoCraft/releases/latest";

#[derive(Clone, Debug)]
pub struct ReleaseInfo {
    pub version: String,
    pub notes: String,
    pub html_url: String,
    pub download_url: String,
    pub asset_name: String,
}

/// Rimuove eventuali file `.old` lasciati da un aggiornamento precedente su Windows.
pub fn cleanup_old_binary() {
    if let Ok(exe) = std::env::current_exe() {
        let mut old = exe.as_os_str().to_os_string();
        old.push(".old");
        let old_path = PathBuf::from(old);
        if old_path.exists() {
            let _ = fs::remove_file(old_path);
        }
    }
}

fn parse_semver(s: &str) -> (u32, u32, u32) {
    let clean = s.trim().trim_start_matches('v').trim_start_matches('V');
    let mut parts = clean.split('.').map(|p| {
        p.chars()
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u32>()
            .unwrap_or(0)
    });
    (
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
        parts.next().unwrap_or(0),
    )
}

pub fn is_newer_version(remote: &str, local: &str) -> bool {
    parse_semver(remote) > parse_semver(local)
}

fn asset_dir_for(os: &str, arch: &str) -> &'static str {
    match (os, arch) {
        ("windows", "aarch64") => "flowgocraft-windows-aarch64",
        ("windows", _) => "flowgocraft-windows-x86_64",
        ("macos", "aarch64") => "flowgocraft-macos-aarch64",
        ("macos", _) => "flowgocraft-macos-x86_64",
        (_, "aarch64") => "flowgocraft-linux-aarch64",
        _ => "flowgocraft-linux-x86_64",
    }
}

fn asset_name_for(os: &str, arch: &str) -> &'static str {
    match (os, arch) {
        ("windows", "aarch64") => "flowgocraft-windows-aarch64.zip",
        ("windows", _) => "flowgocraft-windows-x86_64.zip",
        ("macos", "aarch64") => "flowgocraft-macos-aarch64.tar.gz",
        ("macos", _) => "flowgocraft-macos-x86_64.tar.gz",
        (_, "aarch64") => "flowgocraft-linux-aarch64.tar.gz",
        _ => "flowgocraft-linux-x86_64.tar.gz",
    }
}

fn expected_asset_dir() -> &'static str {
    asset_dir_for(std::env::consts::OS, std::env::consts::ARCH)
}

fn expected_asset_name() -> &'static str {
    asset_name_for(std::env::consts::OS, std::env::consts::ARCH)
}

/// Interroga GitHub Releases per verificare se esiste una versione più recente.
pub fn check_for_update() -> Result<Option<ReleaseInfo>, String> {
    let mut resp = ureq::get(RELEASES_API_URL)
        .header("User-Agent", format!("flowgocraft/{CURRENT_VERSION}"))
        .header("Accept", "application/vnd.github+json")
        .call()
        .map_err(|e| format!("Impossibile contattare GitHub: {e}"))?;

    let body = resp
        .body_mut()
        .read_to_string()
        .map_err(|e| format!("Errore lettura risposta GitHub: {e}"))?;
    let json: Value =
        serde_json::from_str(&body).map_err(|e| format!("Risposta GitHub non valida: {e}"))?;

    let tag = json
        .get("tag_name")
        .and_then(Value::as_str)
        .ok_or("Nessuna release trovata su GitHub.")?;
    if !is_newer_version(tag, CURRENT_VERSION) {
        return Ok(None);
    }

    let wanted = expected_asset_name();
    let assets = json
        .get("assets")
        .and_then(Value::as_array)
        .ok_or("La release non contiene asset scaricabili.")?;
    let asset = assets
        .iter()
        .find(|a| a.get("name").and_then(Value::as_str) == Some(wanted))
        .ok_or_else(|| format!("Asset '{wanted}' non trovato nella release {tag}."))?;
    let download_url = asset
        .get("browser_download_url")
        .and_then(Value::as_str)
        .ok_or("URL di download mancante.")?
        .to_string();

    Ok(Some(ReleaseInfo {
        version: tag.to_string(),
        notes: json
            .get("body")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        html_url: json
            .get("html_url")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        download_url,
        asset_name: wanted.to_string(),
    }))
}

/// Scarica il pacchetto della nuova release, sostituisce l'eseguibile corrente e lo riavvia.
pub fn download_and_install(info: &ReleaseInfo) -> Result<(), String> {
    let current_exe = std::env::current_exe()
        .map_err(|e| format!("Impossibile determinare il percorso dell'eseguibile: {e}"))?;
    let exe_dir = current_exe
        .parent()
        .ok_or("Directory dell'eseguibile non valida.")?;

    let mut resp = ureq::get(&info.download_url)
        .header("User-Agent", format!("flowgocraft/{CURRENT_VERSION}"))
        .call()
        .map_err(|e| format!("Download fallito: {e}"))?;

    let mut archive_bytes = Vec::new();
    resp.body_mut()
        .as_reader()
        .read_to_end(&mut archive_bytes)
        .map_err(|e| format!("Errore durante il download: {e}"))?;

    let tmp_dir = std::env::temp_dir().join(format!("flowgocraft-update-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp_dir);
    fs::create_dir_all(&tmp_dir).map_err(|e| e.to_string())?;

    let extracted_bin = if cfg!(target_os = "windows") {
        let cursor = std::io::Cursor::new(archive_bytes);
        let mut zip =
            zip::ZipArchive::new(cursor).map_err(|e| format!("Archivio ZIP non valido: {e}"))?;
        let mut found = None;
        for i in 0..zip.len() {
            let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
            let name = entry.name().to_string();
            if name.ends_with("flowgocraft.exe") {
                let dst = tmp_dir.join("flowgocraft.exe");
                let mut f = fs::File::create(&dst).map_err(|e| e.to_string())?;
                std::io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
                found = Some(dst);
            } else if name.ends_with("icon.ico") {
                let _ = fs::File::create(exe_dir.join("icon.ico"))
                    .and_then(|mut f| std::io::copy(&mut entry, &mut f));
            }
        }
        found.ok_or("Eseguibile flowgocraft.exe non trovato nell'archivio.")?
    } else {
        let tar_path = tmp_dir.join(&info.asset_name);
        fs::write(&tar_path, &archive_bytes).map_err(|e| e.to_string())?;
        let status = Command::new("tar")
            .args(["-xzf"])
            .arg(&tar_path)
            .args(["-C"])
            .arg(&tmp_dir)
            .status()
            .map_err(|e| format!("Impossibile estrarre l'archivio tar.gz: {e}"))?;
        if !status.success() {
            return Err("Estrazione tar.gz fallita.".into());
        }
        let asset_dir = tmp_dir.join(expected_asset_dir());
        let bin = asset_dir.join("flowgocraft");
        if !bin.exists() {
            return Err("Eseguibile flowgocraft non trovato nell'archivio.".into());
        }
        // Su Linux aggiorna anche icona (hicolor + pixmaps) e .desktop se presenti
        #[cfg(target_os = "linux")]
        {
            if let Ok(home) = std::env::var("HOME") {
                let home_p = PathBuf::from(&home);
                let icon_dir = home_p.join(".local/share/icons/hicolor/256x256/apps");
                let icon_dest = icon_dir.join("flowgocraft.png");
                let pix_dir = home_p.join(".local/share/pixmaps");
                let icon_src = asset_dir.join("icon.png");
                if icon_src.exists() {
                    let _ = fs::create_dir_all(&icon_dir);
                    let _ = fs::copy(&icon_src, &icon_dest);
                    let _ = fs::create_dir_all(&pix_dir);
                    let _ = fs::copy(&icon_src, pix_dir.join("flowgocraft.png"));
                }
                let desktop_src = asset_dir.join("flowgocraft.desktop");
                if desktop_src.exists() {
                    if let Ok(tpl) = fs::read_to_string(&desktop_src) {
                        let rendered = tpl
                            .replace("__EXEC_PATH__", &current_exe.display().to_string())
                            .replace("__ICON_PATH__", &icon_dest.display().to_string());
                        let app_dir = home_p.join(".local/share/applications");
                        let _ = fs::create_dir_all(&app_dir);
                        let _ = fs::write(app_dir.join("flowgocraft.desktop"), rendered);
                    }
                }
            }
        }
        bin
    };

    // Sostituzione sicura dell'eseguibile in esecuzione
    let new_stage = exe_dir.join(if cfg!(target_os = "windows") {
        "flowgocraft.exe.new"
    } else {
        "flowgocraft.new"
    });
    fs::copy(&extracted_bin, &new_stage).map_err(|e| {
        format!(
            "Impossibile scrivere il nuovo eseguibile in {}: {e}",
            exe_dir.display()
        )
    })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&new_stage, fs::Permissions::from_mode(0o755));
        fs::rename(&new_stage, &current_exe)
            .map_err(|e| format!("Impossibile sostituire l'eseguibile: {e}"))?;
    }

    #[cfg(windows)]
    {
        let mut old_path = current_exe.as_os_str().to_os_string();
        old_path.push(".old");
        let old_path = PathBuf::from(old_path);
        let _ = fs::remove_file(&old_path);
        fs::rename(&current_exe, &old_path)
            .map_err(|e| format!("Impossibile rinominare l'eseguibile corrente: {e}"))?;
        fs::rename(&new_stage, &current_exe).map_err(|e| {
            let _ = fs::rename(&old_path, &current_exe);
            format!("Impossibile installare il nuovo eseguibile: {e}")
        })?;
    }

    let _ = fs::remove_dir_all(&tmp_dir);
    let _ = Command::new(&current_exe).spawn();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_semver_tags_correctly() {
        assert!(is_newer_version("v0.2.1", "0.2.0"));
        assert!(is_newer_version("v1.0.0", "0.9.9"));
        assert!(!is_newer_version("v0.2.0", "0.2.0"));
        assert!(!is_newer_version("v0.1.9", "0.2.0"));
    }

    #[test]
    fn resolves_assets_for_x86_64_and_arm64() {
        assert_eq!(
            asset_name_for("windows", "x86_64"),
            "flowgocraft-windows-x86_64.zip"
        );
        assert_eq!(
            asset_name_for("windows", "aarch64"),
            "flowgocraft-windows-aarch64.zip"
        );
        assert_eq!(
            asset_name_for("macos", "x86_64"),
            "flowgocraft-macos-x86_64.tar.gz"
        );
        assert_eq!(
            asset_name_for("macos", "aarch64"),
            "flowgocraft-macos-aarch64.tar.gz"
        );
        assert_eq!(
            asset_name_for("linux", "x86_64"),
            "flowgocraft-linux-x86_64.tar.gz"
        );
        assert_eq!(
            asset_name_for("linux", "aarch64"),
            "flowgocraft-linux-aarch64.tar.gz"
        );
        assert_eq!(
            asset_dir_for("linux", "aarch64"),
            "flowgocraft-linux-aarch64"
        );
        assert_eq!(
            asset_dir_for("windows", "aarch64"),
            "flowgocraft-windows-aarch64"
        );
    }
}
