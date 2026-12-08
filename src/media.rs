//! Transcription locale des vidéos et des fichiers audio.
//!
//! Chaîne : fichier (mp4, mov, m4a, mp3, wav…) → WAV 16 kHz mono → whisper-cli
//! (moteur inclus dans l'application) → texte. Rien ne sort de l'ordinateur :
//! aucun service, aucun identifiant, aucune requête réseau.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

/// Extensions que l'on sait transcrire. Les vidéos sont acceptées telles
/// quelles : seule leur piste sonore est lue.
pub const MEDIA_EXTS: &[&str] = &[
    "mp4", "mov", "m4v", "mkv", "webm", "avi", "mp3", "m4a", "wav", "aac", "aiff", "aif", "flac",
    "ogg", "opus", "caf",
];

pub fn is_media(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| MEDIA_EXTS.contains(&e.to_lowercase().as_str()))
        .unwrap_or(false)
}

#[derive(Clone, Debug)]
pub struct Transcribed {
    pub text: String,
    pub seconds: u32,
    /// Langue reconnue par le moteur (« fr », « en »…). Vide si inconnue.
    pub language: String,
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn exe_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Dossiers où chercher le moteur et son modèle, du plus proche au plus loin.
/// Cela couvre : application lancée depuis le bureau (.app/Contents/MacOS),
/// lancement en développement (target/debug) et moteur installé dans le
/// dossier de données.
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let exe = exe_dir();
    for base in [
        exe.clone(),
        exe.join(".."),
        exe.join("../.."),
        exe.join("../Resources"),
        exe.join("../../Resources"),
    ] {
        dirs.push(base);
    }
    dirs.push(crate::model::data_dir());
    dirs.push(crate::model::data_dir().join("moteur"));
    dirs.push(home().join("Library/Application Support/ReelScope/moteur"));
    dirs.push(PathBuf::from("/usr/local/share/reelscope"));
    dirs
}

/// Cherche un outil externe (yt-dlp, ffmpeg) dans les mêmes dossiers que le
/// moteur. Public pour que la création du raccourci puisse l'embarquer.
pub fn find_tool(names: &[&str]) -> Option<PathBuf> {
    find_file(names)
}

fn find_file(names: &[&str]) -> Option<PathBuf> {
    for dir in search_dirs() {
        let dir = match dir.canonicalize() {
            Ok(d) => d,
            Err(_) => dir,
        };
        for sub in [
            "",
            "whisper",
            "vendor",
            "vendor/whisper",
            "moteur",
            "Resources",
            "Resources/whisper",
        ] {
            let base = if sub.is_empty() {
                dir.clone()
            } else {
                dir.join(sub)
            };
            for name in names {
                let candidate = base.join(name);
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

/// Récupère l'audio d'un reel Instagram à partir de son lien public.
///
/// Passe par `yt-dlp` (outil libre, inclus dans l'application) qui lit la page
/// publique du reel et n'en télécharge que la piste sonore. Aucun identifiant
/// n'est demandé : cela fonctionne pour les publications publiques, et échoue
/// proprement sur les comptes privés.
pub fn download_reel_audio(url: &str, dest: &std::path::Path) -> Result<Vec<PathBuf>, String> {
    static COUNTER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dir = dest.join(format!("reel-{stamp}-{n}"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Dossier temporaire : {e}"))?;

    let tool = find_file(&["yt-dlp", "yt-dlp_macos", "youtube-dl"])
        .ok_or_else(|| "L'outil de récupération audio (yt-dlp) est introuvable.".to_string())?;

    // Délai ferme : sans cela, Instagram (qui exige une session pour la
    // plupart des publications) laissait l'outil attendre indéfiniment, et
    // l'actualisation quotidienne ne se terminait jamais. Mieux vaut abandonner
    // ce lien et passer au suivant.
    let mut child = Command::new(&tool)
        .args([
            "--no-playlist",
            "--no-warnings",
            "--quiet",
            "--no-progress",
            "--socket-timeout",
            "20",
            "--retries",
            "1",
            "--socket-timeout",
            "15",
            "--retries",
            "1",
            "-f",
            "bestaudio/best",
            "-o",
            &dir.join("%(id)s.%(ext)s").to_string_lossy(),
            url,
        ])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Impossible de lancer la récupération audio : {e}"))?;

    // Instagram peut faire patienter très longtemps sur une publication
    // protégée. Au-delà de 75 s, la tentative est abandonnée : une passe
    // quotidienne doit finir, même si elle ne traite pas tout.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(75);
    let mut timed_out = false;
    let output = loop {
        match child.try_wait() {
            Ok(Some(_)) => break child.wait_with_output().ok(),
            Ok(None) => {}
            Err(_) => break None,
        }
        if std::time::Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            timed_out = true;
            break None;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };

    // Une publication peut contenir plusieurs médias (carrousel) : on rend
    // tous les fichiers téléchargés, du plus lourd au plus léger, pour que
    // l'appelant puisse essayer celui qui porte réellement une piste sonore.
    let mut found: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.is_file())
                .filter(|p| {
                    !p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.ends_with(".part") || n.ends_with(".ytdl"))
                        .unwrap_or(false)
                })
                .collect()
        })
        .unwrap_or_default();
    found.sort_by_key(|p| std::cmp::Reverse(std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)));

    match found.first() {
        Some(_) => Ok(found),
        None => {
            let _ = std::fs::remove_dir_all(&dir);
            let err = output
                .as_ref()
                .map(|o| String::from_utf8_lossy(&o.stderr).to_string())
                .unwrap_or_default();
            let lower = err.to_lowercase();
            let hint = if timed_out {
                "Instagram n'a pas répondu (il demande une session pour la plupart \
                 des publications). Abandonné après 75 s pour ne pas bloquer \
                 l'actualisation ; le lien reste dans la bibliothèque."
            } else if lower.contains("login") || lower.contains("private") {
                "Compte privé ou publication réservée aux abonnés : le lien seul ne suffit pas."
            } else if lower.contains("not available") {
                "Cette publication n'a pas de piste audio (photo ou carrousel)."
            } else {
                "Audio indisponible pour ce lien."
            };
            Err(hint.to_string())
        }
    }
}

/// Le moteur de transcription, s'il est présent sur cet ordinateur.
#[derive(Clone, Debug, Default)]
pub struct Transcriber {
    pub bin: Option<PathBuf>,
    pub model: Option<PathBuf>,
}

impl Transcriber {
    pub fn detect() -> Self {
        let bin = std::env::var_os("REELSCOPE_WHISPER_BIN")
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| find_file(&["whisper-cli", "whisper-cpp", "main"]));
        let model = std::env::var_os("REELSCOPE_WHISPER_MODEL")
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| {
                find_file(&[
                    "ggml-small-q5_1.bin",
                    "ggml-base-q5_1.bin",
                    "ggml-base.bin",
                    "ggml-small.bin",
                    "ggml-tiny-q5_1.bin",
                    "ggml-tiny.bin",
                ])
            });
        Transcriber { bin, model }
    }

    pub fn ready(&self) -> bool {
        self.bin.is_some() && self.model.is_some()
    }

    /// Transcrit un reel directement depuis son lien : récupère la piste
    /// sonore, la transcrit, puis efface le fichier temporaire. C'est ce qui
    /// permet à l'application de traiter la liste de reels importée.
    pub fn run_url(&self, url: &str) -> Result<Transcribed, String> {
        let tmp = crate::model::data_dir().join("travail");
        std::fs::create_dir_all(&tmp).map_err(|e| format!("Dossier de travail : {e}"))?;
        let candidates = download_reel_audio(url, &tmp)?;
        let mut last_error = String::from("Audio indisponible pour ce lien.");
        let mut success = None;
        for audio in &candidates {
            match self.run(audio) {
                Ok(t) => {
                    success = Some(t);
                    break;
                }
                Err(e) => {
                    // Une piste muette ou illisible ne condamne pas les autres
                    // médias du carrousel : on garde la dernière raison et on
                    // continue.
                    last_error = e;
                }
            }
        }
        if let Some(dir) = candidates.first().and_then(|p| p.parent()) {
            if dir.starts_with(&tmp) && dir != tmp {
                let _ = std::fs::remove_dir_all(dir);
            }
        }
        match success {
            Some(t) => Ok(t),
            None => Err(last_error),
        }
    }

    /// Transcrit un fichier. Bloquant : à appeler depuis un fil dédié.
    pub fn run(&self, media: &Path) -> Result<Transcribed, String> {
        let bin = self
            .bin
            .clone()
            .ok_or_else(|| "Le moteur de transcription est introuvable.".to_string())?;
        let model = self
            .model
            .clone()
            .ok_or_else(|| "Le modèle de langue est introuvable.".to_string())?;
        if !media.is_file() {
            return Err(format!("Fichier introuvable : {}", media.display()));
        }

        let tmp = crate::model::data_dir().join("travail");
        std::fs::create_dir_all(&tmp).map_err(|e| format!("Dossier de travail : {e}"))?;
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let wav = tmp.join(format!("audio-{stamp}.wav"));

        let prepared = prepare_audio(media, &wav)?;
        let seconds = if prepared {
            wav_duration(&wav)
        } else {
            wav_duration(media)
        };

        let threads = std::thread::available_parallelism()
            .map(|n| n.get().min(8).to_string())
            .unwrap_or_else(|_| "4".to_string());

        let args = vec![
            "-m".to_string(),
            model.to_string_lossy().to_string(),
            "-f".to_string(),
            if prepared {
                wav.to_string_lossy().to_string()
            } else {
                media.to_string_lossy().to_string()
            },
            "-nt".to_string(),
            // Sans `-np` : c'est cette sortie qui porte la ligne
            // « auto-detected language », et donc la langue du reel. Avec
            // `-np`, `language` restait vide pour toutes les transcriptions et
            // aucun reel ne pouvait être marqué « transcrit automatiquement ».
            // Les lignes de progression sont filtrées par `clean_transcript`.
            "-t".to_string(),
            threads,
            "-l".to_string(),
            "auto".to_string(),
        ];

        let out = Command::new(&bin)
            .args(&args)
            .output()
            .map_err(|e| format!("Impossible de lancer le moteur : {e}"))?;
        if prepared {
            let _ = std::fs::remove_file(&wav);
        }
        if !out.status.success() {
            let err = String::from_utf8_lossy(&out.stderr);
            let last = err
                .lines()
                .filter(|l| !l.trim().is_empty())
                .rev()
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join(" · ");
            return Err(if last.is_empty() {
                "Le moteur n'a pas pu lire cette piste audio.".to_string()
            } else {
                format!("Le moteur a échoué : {last}")
            });
        }

        let raw = String::from_utf8_lossy(&out.stdout);
        // La langue est annoncée sur la sortie d'erreur du moteur, pas sur la
        // sortie standard : ne lire que `stdout` laissait `language` vide pour
        // 100 % des transcriptions. On regarde les deux flux.
        let stderr = String::from_utf8_lossy(&out.stderr);
        // La ligne réelle est « whisper_full_with_state: auto-detected
        // language: fr (p = 0.999) » : on cherche le motif, pas un préfixe.
        let language = raw
            .lines()
            .chain(stderr.lines())
            .find_map(|l| l.find("auto-detected language:").map(|p| &l[p..]))
            .map(|l| {
                l.trim_start_matches("auto-detected language:")
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_matches(|c: char| !c.is_alphabetic())
                    .to_string()
            })
            .unwrap_or_default();
        let text = clean_transcript(&raw);
        if text.is_empty() {
            return Err(
                "Pas de parole : seulement de la musique ou du bruit (rien à retranscrire)."
                    .to_string(),
            );
        }
        Ok(Transcribed {
            text,
            seconds,
            language,
        })
    }
}

/// Convertit n'importe quelle piste en WAV 16 kHz mono, ce que le moteur lit
/// sans dépendance. Renvoie `false` quand le fichier est déjà un WAV exploitable.
fn prepare_audio(input: &Path, wav: &Path) -> Result<bool, String> {
    let ext = input
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    if ext == "wav" || ext == "aiff" || ext == "aif" || ext == "caf" {
        // Le moteur lit ces formats directement.
        return Ok(false);
    }

    #[cfg(target_os = "macos")]
    {
        let out = Command::new("/usr/bin/afconvert")
            .args([
                "-f",
                "WAVE",
                "-d",
                "LEI16@16000",
                "-c",
                "1",
                &input.to_string_lossy(),
                &wav.to_string_lossy(),
            ])
            .output()
            .map_err(|e| format!("Conversion audio impossible : {e}"))?;
        if out.status.success() {
            return Ok(true);
        }
        // afconvert ne gère pas certains conteneurs : on tente ffmpeg s'il est là.
        if let Some(ff) = find_file(&["ffmpeg"]) {
            let ok = Command::new(ff)
                .args([
                    "-y",
                    "-i",
                    &input.to_string_lossy(),
                    "-ar",
                    "16000",
                    "-ac",
                    "1",
                    "-f",
                    "wav",
                    &wav.to_string_lossy(),
                ])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                return Ok(true);
            }
        }
        Err("Cette vidéo n'a pas pu être convertie en audio lisible.".to_string())
    }

    #[cfg(not(target_os = "macos"))]
    {
        if let Some(ff) = find_file(&["ffmpeg"]) {
            let ok = Command::new(ff)
                .args([
                    "-y",
                    "-i",
                    &input.to_string_lossy(),
                    "-ar",
                    "16000",
                    "-ac",
                    "1",
                    "-f",
                    "wav",
                    &wav.to_string_lossy(),
                ])
                .output()
                .map(|o| o.status.success())
                .unwrap_or(false);
            if ok {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// Durée approchée d'un WAV PCM 16 bits mono 16 kHz, lue dans l'en-tête.
fn wav_duration(path: &Path) -> u32 {
    let bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    if bytes < 44 {
        return 0;
    }
    ((bytes - 44) / 32_000) as u32
}

/// Le moteur sort parfois des marqueurs ([BLANK_AUDIO], (musique), *rires*).
/// On les retire pour ne garder que les mots réellement prononcés.
pub fn clean_transcript(raw: &str) -> String {
    let mut out = String::new();
    for line in raw.lines() {
        let mut l = line.trim().to_string();
        // Les timestamps éventuels « [00:00:00.000 --> ...] » sont coupés.
        if l.starts_with('[') {
            if let Some(pos) = l.find(']') {
                if l[..pos].contains(':') {
                    l = l[pos + 1..].trim().to_string();
                }
            }
        }
        if l.is_empty() {
            continue;
        }
        let bracketed = (l.starts_with('[') && l.ends_with(']'))
            || (l.starts_with('(') && l.ends_with(')'));
        if bracketed {
            continue;
        }
        if l == "---" || l.contains("auto-detected language") || l.contains("whisper_print") {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(&l);
    }
    // Espaces multiples et répétitions de points de suspension.
    let mut clean = String::with_capacity(out.len());
    let mut prev_space = false;
    for c in out.chars() {
        if c.is_whitespace() {
            if !prev_space {
                clean.push(' ');
            }
            prev_space = true;
        } else {
            prev_space = false;
            clean.push(c);
        }
    }
    clean.trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_media_extensions() {
        assert!(is_media(Path::new("/tmp/a.mp4")));
        assert!(is_media(Path::new("/tmp/a.MOV")));
        assert!(is_media(Path::new("/tmp/a.m4a")));
        assert!(!is_media(Path::new("/tmp/a.json")));
        assert!(!is_media(Path::new("/tmp/a.txt")));
    }

    #[test]
    fn strips_engine_noise() {
        let raw = "\n [BLANK_AUDIO]\nBonjour à tous.\n(musique)\n---\n";
        assert_eq!(clean_transcript(raw), "Bonjour à tous.");
        let raw2 = "[00:00:12.400 --> 00:00:15.200]  Le sommeil se joue le soir.\n";
        assert_eq!(clean_transcript(raw2), "Le sommeil se joue le soir.");
    }

    #[test]
    fn collapses_spaces() {
        assert_eq!(clean_transcript("  trop    d'espaces  ici  "), "trop d'espaces ici");
    }
}
