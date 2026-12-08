//! Création d'une icône de lancement sur le Bureau.
//!
//! Créer un vrai raccourci macOS demande un paquet `.app` : un dossier avec
//! une structure fixe, l'exécutable dedans, un `Info.plist` et les ressources
//! (le moteur de transcription). C'est ce que fait ce module, sans script
//! externe ni outil de développement : le paquet est assemblé à partir de
//! l'exécutable en cours et copié sur le Bureau.

use std::path::{Path, PathBuf};

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn desktop_dir() -> PathBuf {
    home().join("Desktop")
}

fn exe_path() -> Result<PathBuf, String> {
    std::env::current_exe().map_err(|e| format!("Exécutable introuvable : {e}"))
}

fn copy_dir(src: &Path, dest: &Path) -> std::io::Result<u64> {
    let mut count = 0;
    std::fs::create_dir_all(dest)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let path = entry.path();
        let target = dest.join(entry.file_name());
        if path.is_dir() {
            count += copy_dir(&path, &target)?;
        } else {
            std::fs::copy(&path, &target)?;
            count += 1;
        }
    }
    Ok(count)
}

/// Dossier du moteur, s'il est présent à côté de l'application.
fn engine_dir() -> Option<PathBuf> {
    let exe = exe_path().ok()?;
    let dir = exe.parent()?.to_path_buf();
    let mut candidates = vec![
        dir.join("vendor/whisper"),
        dir.join("../vendor/whisper"),
        dir.join("../../vendor/whisper"),
        dir.join("whisper"),
    ];
    if let Some(t) = crate::media::Transcriber::detect().bin {
        if let Some(parent) = t.parent() {
            candidates.push(parent.to_path_buf());
        }
    }
    candidates.into_iter().find(|p| p.is_dir())
}

/// Assemble `ReelScope.app` sur le Bureau et renvoie le chemin final.
///
/// Le paquet est autonome : le binaire et le moteur de transcription voyagent
/// ensemble, donc un double-clic fonctionne même si le dossier de départ est
/// déplacé.
pub fn install_desktop_app() -> Result<PathBuf, String> {
    let exe = exe_path()?;
    let app = desktop_dir().join("ReelScope.app");
    let contents = app.join("Contents");
    let macos = contents.join("MacOS");
    let resources = contents.join("Resources");

    if app.exists() {
        std::fs::remove_dir_all(&app).map_err(|e| format!("Ancienne version : {e}"))?;
    }
    std::fs::create_dir_all(&macos).map_err(|e| format!("Dossier : {e}"))?;
    std::fs::create_dir_all(&resources).map_err(|e| format!("Dossier : {e}"))?;

    let bin_dest = macos.join("reelscope");
    std::fs::copy(&exe, &bin_dest).map_err(|e| format!("Copie de l'application : {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&bin_dest, std::fs::Permissions::from_mode(0o755));
    }

    if let Some(src) = engine_dir() {
        let dest = resources.join("whisper");
        copy_dir(&src, &dest).map_err(|e| format!("Copie du moteur : {e}"))?;
        // L'utilisateur lance depuis le Bureau : on retire la quarantaine et
        // on rend le moteur exécutable (la copie perd parfois ce bit).
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(entries) = std::fs::read_dir(&dest) {
                for e in entries.flatten() {
                    let p = e.path();
                    if p.is_file() {
                        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o755));
                    }
                }
            }
        }
    } else {
        return Err(
            "Le moteur de transcription n'a pas été trouvé à côté de l'application."
                .to_string(),
        );
    }

    // L'outil de récupération audio voyage aussi avec l'application : sans lui,
    // les reels importés par lien ne pourraient pas être écoutés.
    if let Some(tool) = crate::media::find_tool(&["yt-dlp", "yt-dlp_macos"]) {
        let dest = resources.join("yt-dlp");
        std::fs::copy(&tool, &dest).map_err(|e| format!("Copie de l'outil audio : {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(0o755));
        }
    }

    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>ReelScope</string>
  <key>CFBundleDisplayName</key><string>ReelScope</string>
  <key>CFBundleIdentifier</key><string>local.reelscope.app</string>
  <key>CFBundleVersion</key><string>{version}</string>
  <key>CFBundleShortVersionString</key><string>{version}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleExecutable</key><string>reelscope</string>
  <key>CFBundleIconFile</key><string>ReelScope</string>
  <key>LSMinimumSystemVersion</key><string>10.15</string>
  <key>NSHighResolutionCapable</key><true/>
  <key>NSSupportsAutomaticGraphicsSwitching</key><true/>
</dict>
</plist>
"#,
        version = env!("CARGO_PKG_VERSION")
    );
    std::fs::write(contents.join("Info.plist"), plist)
        .map_err(|e| format!("Description du paquet : {e}"))?;

    // Icône : un PNG simple suffit à macOS, mais un .icns est plus propre.
    // On dessine l'icône en mémoire (carrelage violet + triangle de lecture)
    // puis on l'emballe, sans dépendance à un fichier externe.
    if let Ok(icns) = build_icon() {
        let _ = std::fs::write(resources.join("ReelScope.icns"), icns);
    }

    // Indispensable : sans cela, Gatekeeper bloque une application copiée
    // depuis un dossier de travail.
    let _ = std::process::Command::new("xattr")
        .args(["-cr", &app.to_string_lossy()])
        .status();

    Ok(app)
}

/// Test point-dans-triangle (produits vectoriels de même signe).
fn point_in_triangle(p: (f32, f32), a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let d1 = (p.0 - b.0) * (a.1 - b.1) - (a.0 - b.0) * (p.1 - b.1);
    let d2 = (p.0 - c.0) * (b.1 - c.1) - (b.0 - c.0) * (p.1 - c.1);
    let d3 = (p.0 - a.0) * (c.1 - a.1) - (c.0 - a.0) * (p.1 - a.1);
    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;
    !(has_neg && has_pos)
}

/// Fabrique un `.icns` minimal (icône 512×512) directement en mémoire.
/// Reproduit à l'identique le logo de la sidebar (36×36) : carré violet uni,
/// pastille corail en haut à droite, triangle play blanc centré.
fn build_icon() -> Result<Vec<u8>, String> {
    let size: u32 = 512;
    // Le logo de la sidebar fait 36×36 : on garde exactement ses proportions.
    let u = size as f32 / 36.0;
    let mut rgba: Vec<u8> = Vec::with_capacity((size * size * 4) as usize);
    let violet = [109u8, 80u8, 206u8, 255u8];
    let coral = [221u8, 79u8, 56u8, 255u8];
    let white = [255u8, 255u8, 255u8, 255u8];
    let radius = 11.0 * u;
    let cx = size as f32 / 2.0;
    let cy = size as f32 / 2.0;
    let dot = (size as f32 - 8.0 * u, 8.0 * u);
    let dot_r = 4.0 * u;
    // Triangle de la sidebar : (cx-3.5, cy-6), (cx+5, cy), (cx-3.5, cy+6).
    let tri = [
        (cx - 3.5 * u, cy - 6.0 * u),
        (cx + 5.0 * u, cy),
        (cx - 3.5 * u, cy + 6.0 * u),
    ];
    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            // Coins arrondis, même rayon relatif que le logo de la sidebar.
            let qx = fx.clamp(radius, size as f32 - radius);
            let qy = fy.clamp(radius, size as f32 - radius);
            if ((fx - qx).powi(2) + (fy - qy).powi(2)).sqrt() > radius {
                rgba.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let mut px = violet;
            if ((fx - dot.0).powi(2) + (fy - dot.1).powi(2)).sqrt() <= dot_r {
                px = coral;
            }
            if point_in_triangle((fx, fy), tri[0], tri[1], tri[2]) {
                px = white;
            }
            rgba.extend_from_slice(&px);
        }
    }
    let png = {
        let img = image::RgbaImage::from_raw(size, size, rgba)
            .ok_or_else(|| "icône : tampon incohérent".to_string())?;
        let mut buf = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)
            .map_err(|e| format!("icône : {e}"))?;
        buf
    };
    // Conteneur ICNS avec un seul bloc 512×512 (`ic09`).
    let mut out = Vec::new();
    out.extend_from_slice(b"icns");
    let total = 8 + 8 + png.len();
    out.extend_from_slice(&(total as u32).to_be_bytes());
    out.extend_from_slice(b"ic09");
    out.extend_from_slice(&((8 + png.len()) as u32).to_be_bytes());
    out.extend_from_slice(&png);
    Ok(out)
}

/// Installe une tâche quotidienne (launchd sur macOS) qui rafraîchit la veille
/// sans ouvrir de fenêtre : boîte de dépôt, transcription des nouveautés et
/// compte rendu du jour.
///
/// Sans cela, « une actualisation par jour » dépendrait de l'ouverture de
/// l'application par la personne — ce qui n'est pas une actualisation
/// automatique.
pub fn install_daily_schedule(hour: u32, minute: u32) -> Result<PathBuf, String> {
    // La tâche doit survivre au déplacement du dossier de travail : si
    // l'application est installée sur le Bureau, c'est SA copie qu'on
    // planifie, pas le binaire de compilation.
    let installed = desktop_dir().join("ReelScope.app/Contents/MacOS/reelscope");
    let exe = if installed.is_file() {
        installed
    } else {
        exe_path()?
    };
    let label = "local.reelscope.daily";
    let dir = home().join("Library/LaunchAgents");
    std::fs::create_dir_all(&dir).map_err(|e| format!("Dossier LaunchAgents : {e}"))?;
    let plist_path = dir.join(format!("{label}.plist"));
    let log_dir = crate::model::data_dir().join("journaux");
    let _ = std::fs::create_dir_all(&log_dir);
    let log = log_dir.join("actualisation.log");

    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key><string>{label}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe}</string>
    <string>--refresh</string>
  </array>
  <key>StartCalendarInterval</key>
  <dict>
    <key>Hour</key><integer>{hour}</integer>
    <key>Minute</key><integer>{minute}</integer>
  </dict>
  <key>RunAtLoad</key><false/>
  <key>EnvironmentVariables</key>
  <dict>
    <key>PATH</key><string>/opt/homebrew/bin:/usr/local/bin:/Users/devops/.hermes/tools/ffmpeg-9.0.1-darwin-x64:/usr/bin:/bin</string>
  </dict>
  <key>StandardOutPath</key><string>{log}</string>
  <key>StandardErrorPath</key><string>{log}</string>
</dict>
</plist>
"#,
        label = label,
        exe = exe.display(),
        hour = hour,
        minute = minute,
        log = log.display()
    );
    std::fs::write(&plist_path, plist).map_err(|e| format!("Écriture de la tâche : {e}"))?;

    // launchd recharge la définition : sans unload préalable, une tâche déjà
    // chargée garde ses anciens horaires.
    let _ = std::process::Command::new("launchctl")
        .args(["unload", &plist_path.to_string_lossy()])
        .status();
    let status = std::process::Command::new("launchctl")
        .args(["load", &plist_path.to_string_lossy()])
        .status()
        .map_err(|e| format!("launchctl : {e}"))?;
    if !status.success() {
        return Err("launchd a refusé la tâche. Réessayez depuis l'application installée sur le Bureau.".to_string());
    }
    Ok(plist_path)
}

/// Vrai si la tâche quotidienne est déjà en place.
pub fn daily_schedule_installed() -> bool {
    home()
        .join("Library/LaunchAgents/local.reelscope.daily.plist")
        .is_file()
}

/// Retire la tâche quotidienne.
pub fn remove_daily_schedule() -> Result<(), String> {
    let path = home().join("Library/LaunchAgents/local.reelscope.daily.plist");
    if path.is_file() {
        let _ = std::process::Command::new("launchctl")
            .args(["unload", &path.to_string_lossy()])
            .status();
        std::fs::remove_file(&path).map_err(|e| format!("Suppression : {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_is_an_icns_container() {
        let icns = build_icon().expect("icône");
        assert_eq!(&icns[..4], b"icns");
        assert!(icns.len() > 1000);
        let declared = u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize;
        assert_eq!(declared, icns.len());
    }
}
