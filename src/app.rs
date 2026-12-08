use crate::model::{date_from_iso, date_str, now_epoch, Reel, Store, DAY};
use eframe::egui;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

/// Récupération des réels enregistrés depuis le navigateur connecté.
///
/// Le pont est un script Python qui parle à l'onglet Instagram via le protocole
/// de débogage Chrome. Il vit dans le dossier de données de l'application, et
/// non sur le Bureau : macOS protège le Bureau (TCC), et un script exécuté
/// depuis là échouait avec « Operation not permitted ».
pub struct Bridge {
    pub state: BridgeState,
    rx: Option<Receiver<BridgeMsg>>,
    pub progress: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BridgeState {
    Idle,
    Running,
    Done { found: usize, imported: usize },
    Failed(String),
}

pub enum BridgeMsg {
    Line(String),
    Finished { result: Result<(usize, usize), String> },
}

impl Default for Bridge {
    fn default() -> Self {
        Bridge {
            state: BridgeState::Idle,
            rx: None,
            progress: Vec::new(),
        }
    }
}

impl Bridge {
    pub fn running(&self) -> bool {
        matches!(self.state, BridgeState::Running)
    }
}

/// Chemin du pont : données de l'application, jamais le Bureau.
pub fn bridge_dir() -> PathBuf {
    crate::model::data_dir().join("pont")
}

/// Interpréteur Python de l'environnement isolé du pont, s'il existe.
fn bridge_python() -> Option<PathBuf> {
    let p = bridge_dir().join(".venv/bin/python");
    p.is_file().then_some(p)
}

/// Le pont est-il installé et prêt à tourner ?
pub fn bridge_ready() -> bool {
    bridge_dir().join("recuperer_reels.py").is_file() && bridge_python().is_some()
}

/// Dossier de profil du navigateur qui détient la session Instagram.
///
/// On ne devine pas : on lit la base de cookies et on regarde qui a un
/// `sessionid` vivant. Brave et Chrome n'ont pas les mêmes profils sur cette
/// machine, et viser le mauvais ne rend pas une erreur — il rend une session
/// non connectée, donc une liste vide. C'est ce qui a produit 12 réels au lieu
/// de 1 845 : la session vivait dans Chrome profil 1, le pont interrogeait
/// Brave.
///
/// La lecture se fait en copie : la base d'un navigateur ouvert est verrouillée,
/// et on ne veut surtout pas écrire dedans.
pub fn session_browser() -> Option<(String, String)> {
    let home = std::env::var_os("HOME").map(PathBuf::from)?;
    let bases = [
        (
            "Brave",
            home.join("Library/Application Support/BraveSoftware/Brave-Browser"),
        ),
        (
            "Chrome",
            home.join("Library/Application Support/Google/Chrome"),
        ),
    ];
    for (name, base) in bases {
        let mut profiles: Vec<PathBuf> = vec![base.join("Default")];
        // Les profils nommés « Profile 1 », « Profile 2 »… sont ceux où
        // Chrome range une session secondaire.
        if let Ok(rd) = std::fs::read_dir(&base) {
            for e in rd.filter_map(|e| e.ok()) {
                let p = e.path();
                let n = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if n.starts_with("Profile ") && p.join("Cookies").is_file() {
                    profiles.push(p);
                }
            }
        }
        for prof in profiles {
            let cookies = prof.join("Cookies");
            if !cookies.is_file() {
                continue;
            }
            let Ok(bytes) = std::fs::read(&cookies) else { continue };
            // Recherche du nom de cookie dans le fichier : « sessionid » est
            // stocké en clair, seule sa valeur est chiffrée. On ne lit donc
            // aucun secret, uniquement la présence du nom.
            if contains_subslice(&bytes, b"sessionid") && contains_subslice(&bytes, b"instagram") {
                let label = prof
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Default")
                    .to_string();
                return Some((name.to_string(), label));
            }
        }
    }
    None
}

fn contains_subslice(hay: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || hay.len() < needle.len() {
        return false;
    }
    hay.windows(needle.len()).any(|w| w == needle)
}

/// Le navigateur expose-t-il le port de débogage ?
///
/// Testé une fois à l'ouverture et après chaque tentative, pas à chaque image :
/// une connexion TCP par image figerait l'affichage. Sans ce test en amont, la
/// personne ne découvrait le prérequis qu'après un échec, alors qu'il se sait
/// avant tout clic.
///
/// Le port est lisible par `REELSCOPE_BRIDGE_PORT` : sans cela, impossible de
/// vérifier le comportement « port fermé » sur une machine où Brave l'ouvre.
pub fn bridge_port() -> u16 {
    std::env::var("REELSCOPE_BRIDGE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(9222)
}

pub fn bridge_port_open() -> bool {
    let addr = format!("127.0.0.1:{}", bridge_port());
    std::net::TcpStream::connect_timeout(
        &addr.parse().expect("adresse valide"),
        Duration::from_millis(600),
    )
    .is_ok()
}

/// Un travail de transcription en cours ou terminé, suivi par l'écran.
pub struct Job {
    pub id: u64,
    pub label: String,
    pub state: JobState,
}

#[derive(Clone)]
pub enum JobState {
    Queued,
    Running,
    Done(String),
    Failed(String),
}

/// Message qu'un fil de travail renvoie vers l'interface.
pub enum WorkerMsg {
    Started(u64),
    Finished {
        id: u64,
        text: String,
        seconds: u32,
        language: String,
    },
    Failed {
        id: u64,
        error: String,
    },
    AllDone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Dashboard,
    Reels,
    /// Réels rangés par collection Instagram d'origine.
    Collections,
    Transcribe,
    /// Catalogue des outils dont parlent les reels, classés par famille.
    Tools,
    Report,
    Settings,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StatusFilter {
    All,
    Done,
    Todo,
    /// Réels jamais marqués comme lus — le filtre le plus utile quand la
    /// bibliothèque dépasse ce qu'on peut parcourir à la main.
    Unseen,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReportRange {
    Week,
    Month,
    All,
}

impl ReportRange {
    pub fn label(self) -> &'static str {
        match self {
            ReportRange::Week => "7 jours",
            ReportRange::Month => "30 jours",
            ReportRange::All => "Tout",
        }
    }
    pub fn days(self) -> Option<i64> {
        match self {
            ReportRange::Week => Some(7),
            ReportRange::Month => Some(30),
            ReportRange::All => None,
        }
    }
}

pub struct Draft {
    pub id: Option<u64>,
    pub title: String,
    pub author: String,
    pub url: String,
    pub theme: String,
    pub date: String,
    pub seconds: String,
    pub transcript: String,
    pub source: String,
    pub language: String,
    pub error: Option<String>,
}

impl Draft {
    pub fn new() -> Self {
        Draft {
            id: None,
            title: String::new(),
            author: String::new(),
            url: String::new(),
            theme: String::new(),
            date: date_str(now_epoch()),
            seconds: String::new(),
            transcript: String::new(),
            source: String::new(),
            language: String::new(),
            error: None,
        }
    }

    pub fn from_reel(r: &Reel) -> Self {
        Draft {
            id: Some(r.id),
            title: r.title.clone(),
            author: r.author.clone(),
            url: r.url.clone(),
            theme: r.theme.clone(),
            date: r.date.clone(),
            seconds: if r.seconds > 0 {
                r.seconds.to_string()
            } else {
                String::new()
            },
            transcript: r.transcript.clone(),
            source: r.source.clone(),
            language: r.language.clone(),
            error: None,
        }
    }
}

pub struct ShotState {
    pub path: PathBuf,
    pub frame: u32,
    pub requested: bool,
}

pub struct App {
    pub store: Store,
    pub page: Page,
    pub selected: Option<u64>,
    pub query: String,
    pub theme_filter: Option<String>,
    pub status_filter: StatusFilter,
    pub editor: Option<Draft>,
    pub report_range: ReportRange,
    pub toast: Option<(String, Instant)>,
    pub confirm_delete: Option<u64>,
    pub confirm_clear: bool,
    pub confirm_demo: bool,
    pub shot: Option<ShotState>,
    last_due_check: Instant,
    /// Moteur de transcription local, détecté au démarrage.
    pub transcriber: crate::media::Transcriber,
    /// File de transcription affichée à l'écran.
    pub jobs: Vec<Job>,
    tx: Option<Sender<WorkerMsg>>,
    rx: Option<Receiver<WorkerMsg>>,
    /// Un seul lot à la fois : le moteur prend déjà tous les cœurs.
    pub batch_running: bool,
    /// Récupération des réels enregistrés depuis le navigateur connecté.
    pub bridge: Bridge,
    /// Filtre de l'écran Outils : famille sélectionnée.
    pub tool_filter: Option<String>,
    /// N'afficher que les outils dont le nom a été vérifié à l'image.
    ///
    /// Sans ce filtre, les outils vérifiés sont invisibles : ils vivent dans
    /// des familles repliées par défaut, et les cinq lignes montrées par
    /// famille sont les plus citées — jamais eux. L'utilisateur voyait passer
    /// la mise à jour sans rien remarquer.
    pub tool_verifies_only: bool,
    /// Collection Instagram sélectionnée dans « Mes reels », pour ne voir que
    /// les réels d'une collection précise.
    pub collection_filter: Option<String>,
    /// Familles dépliées dans l'écran Outils.
    pub tool_open: Vec<String>,
    /// La commande d'ouverture de Brave a été copiée : le bouton le confirme
    /// pendant quelques secondes. Un état local ne durerait qu'une image,
    /// donc serait invisible.
    pub bridge_copied: bool,
}

/// Ajoute les entrées d'une collecte à la référence de la précédente.
///
/// La référence sert à reconnaître le déjà-vu : elle doit donc grossir, jamais
/// rétrécir. Fusionner sur le code du reel (et non sur l'URL, qui varie entre
/// `/p/` et `/reel/` pour le même contenu) évite les doublons.
fn merge_reference(reference: &Path, fresh: &Path) {
    use serde_json::Value;
    let read = |p: &Path| -> Vec<Value> {
        std::fs::read_to_string(p)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| {
                v.get("saved_saved_media")
                    .and_then(|a| a.as_array())
                    .cloned()
            })
            .unwrap_or_default()
    };
    let mut items = read(reference);
    let fresh_items = read(fresh);
    if fresh_items.is_empty() {
        return;
    }
    let code = |v: &Value| -> String {
        v.get("href")
            .and_then(|h| h.as_str())
            .and_then(|h| {
                h.split('/')
                    .rev()
                    .find(|s| !s.is_empty() && *s != "p" && *s != "reel")
                    .map(|s| s.to_string())
            })
            .unwrap_or_default()
    };
    let existing: std::collections::HashSet<String> = items.iter().map(code).collect();
    let before = items.len();
    for v in fresh_items {
        if !existing.contains(&code(&v)) {
            items.push(v);
        }
    }
    if items.len() == before {
        return;
    }
    let doc = serde_json::json!({ "saved_saved_media": items });
    if let Ok(s) = serde_json::to_string(&doc) {
        let _ = std::fs::write(reference, s);
    }
}

impl App {
    pub fn new(shot: Option<PathBuf>) -> Self {
        let store = Store::load();
        App {
            store,
            page: Page::Dashboard,
            selected: None,
            query: String::new(),
            theme_filter: None,
            status_filter: StatusFilter::All,
            editor: None,
            report_range: ReportRange::Week,
            toast: None,
            confirm_delete: None,
            confirm_clear: false,
            confirm_demo: false,
            shot: shot.map(|path| ShotState {
                path,
                frame: 0,
                requested: false,
            }),
            last_due_check: Instant::now(),
            transcriber: crate::media::Transcriber::detect(),
            jobs: Vec::new(),
            tx: None,
            rx: None,
            batch_running: false,
            bridge: Bridge::default(),
            tool_filter: None,
            tool_verifies_only: false,
            collection_filter: None,
            tool_open: Vec::new(),
            bridge_copied: false,
        }
    }

    /// Démarre la transcription d'une liste de reels, un par un, dans un fil
    /// séparé : la fenêtre reste réactive et le texte apparaît au fur et à
    /// mesure. Le résultat revient par canal, jamais par mémoire partagée.
    pub fn transcribe_many(&mut self, ids: Vec<u64>, ctx: &egui::Context) {
        if ids.is_empty() || self.batch_running {
            return;
        }
        if !self.transcriber.ready() {
            self.toast("Le moteur de transcription est introuvable sur cet ordinateur.");
            return;
        }
        let (tx, rx) = channel();
        let worker_tx = tx.clone();
        let ctx = ctx.clone();
        let engine = self.transcriber.clone();
        // Deux sortes de sources : un fichier déjà sur le disque, ou un lien
        // de reel dont il faut d'abord récupérer la piste sonore.
        let mut work: Vec<(u64, String, String, bool)> = Vec::new();
        for id in &ids {
            if let Some(r) = self.store.reels.iter().find(|r| r.id == *id) {
                if !r.source.is_empty() && Path::new(&r.source).is_file() {
                    work.push((r.id, r.source.clone(), r.title.clone(), false));
                } else if crate::model::is_reel_url(&r.url) {
                    work.push((r.id, r.url.clone(), r.title.clone(), true));
                }
            }
        }
        if work.is_empty() {
            self.toast("Aucune vidéo ni lien de reel à transcrire.");
            return;
        }
        self.jobs = work
            .iter()
            .map(|(id, _, label, _)| Job {
                id: *id,
                label: label.clone(),
                state: JobState::Queued,
            })
            .collect();
        self.batch_running = true;
        self.rx = Some(rx);
        self.tx = Some(tx);
        std::thread::spawn(move || {
            for (id, source, _, is_url) in work {
                let _ = worker_tx.send(WorkerMsg::Started(id));
                ctx.request_repaint();
                let result = if is_url {
                    engine.run_url(&source)
                } else {
                    engine.run(Path::new(&source))
                };
                match result {
                    Ok(t) => {
                        let _ = worker_tx.send(WorkerMsg::Finished {
                            id,
                            text: t.text,
                            seconds: t.seconds,
                            language: t.language,
                        });
                    }
                    Err(e) => {
                        let _ = worker_tx.send(WorkerMsg::Failed { id, error: e });
                    }
                }
                ctx.request_repaint();
            }
            let _ = worker_tx.send(WorkerMsg::AllDone);
            ctx.request_repaint();
        });
    }

    /// Absorbe les messages du fil de transcription. Appelée à chaque image :
    /// quand un travail se termine, le reel est mis à jour et sauvegardé.
    pub fn pump_jobs(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.rx else { return };
        let mut incoming = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            incoming.push(msg);
        }
        if incoming.is_empty() {
            if self.batch_running {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
            return;
        }
        for msg in incoming {
            match msg {
                WorkerMsg::Started(id) => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = JobState::Running;
                    }
                }
                WorkerMsg::Finished {
                    id,
                    text,
                    seconds,
                    language,
                } => {
                    let label = text.chars().take(90).collect::<String>();
                    self.store.apply_transcription(id, &text, seconds, &language);
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = JobState::Done(label);
                    }
                }
                WorkerMsg::Failed { id, error } => {
                    if let Some(j) = self.jobs.iter_mut().find(|j| j.id == id) {
                        j.state = JobState::Failed(error);
                    }
                }
                WorkerMsg::AllDone => {
                    self.batch_running = false;
                    let ok = self
                        .jobs
                        .iter()
                        .filter(|j| matches!(j.state, JobState::Done(_)))
                        .count();
                    let failed = self.jobs.len() - ok;
                    self.toast(if failed == 0 {
                        format!("{ok} reel(s) transcrit(s) et rangés par thématique.")
                    } else {
                        format!("{ok} reel(s) transcrit(s), {failed} sans texte exploitable.")
                    });
                }
            }
        }
        ctx.request_repaint();
    }

    /// Pourcentage d'avancement du lot en cours, pour la barre de progression.
    pub fn jobs_progress(&self) -> f32 {
        if self.jobs.is_empty() {
            return 0.0;
        }
        let done = self
            .jobs
            .iter()
            .filter(|j| matches!(j.state, JobState::Done(_) | JobState::Failed(_)))
            .count();
        done as f32 / self.jobs.len() as f32
    }

    pub fn toast(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    /// Lance la récupération des réels enregistrés depuis le navigateur.
    ///
    /// Le pont écrit un `saved_posts.json` puis on l'importe avec le même
    /// chemin de code que le bouton d'import manuel : une seule façon de créer
    /// des reels par lien, donc un seul endroit où les doublons sont évités.
    /// Le port de débogage n'est jamais ouvert par nous : un redémarrage du
    /// navigateur invaliderait la session Instagram, et c'est à la personne de
    /// décider. On dit quoi faire et on s'arrête.
    pub fn start_bridge(&mut self, ctx: &egui::Context) {
        if self.bridge.running() {
            return;
        }
        if !bridge_ready() {
            self.bridge.state = BridgeState::Failed(
                "Le pont de récupération n'est pas installé. Utilisez l'import du fichier JSON."
                    .to_string(),
            );
            return;
        }
        let port_ok = bridge_port_open();
        if !port_ok {
            self.bridge.state = BridgeState::Failed(
                "Brave doit être ouvert avec le port de débogage (commande affichée ci-dessous). \
                 Je ne redémarre pas votre navigateur moi-même : cela fermerait votre session."
                    .to_string(),
            );
            return;
        }

        let Some(python) = bridge_python() else {
            self.bridge.state = BridgeState::Failed("Environnement du pont introuvable.".to_string());
            return;
        };
        let script = bridge_dir().join("recuperer_reels.py");
        // Deux fichiers distincts, exprès : `recuperation.json` est la référence
        // de la collecte précédente, `recuperation-new.json` le résultat de
        // celle en cours. Écrire dans le même fichier effacerait la référence
        // avant de l'avoir lue, et l'arrêt anticipé ne marcherait jamais.
        let reference = crate::model::data_dir().join("pont/recuperation.json");
        let out = crate::model::data_dir().join("pont/recuperation-new.json");
        let port = bridge_port();
        // On vise le navigateur qui détient réellement la session : viser le
        // mauvais ne produit pas d'erreur, seulement une liste vide.
        let (browser, profile) = session_browser().unwrap_or_else(|| {
            ("Brave".to_string(), "Default".to_string())
        });
        self.bridge.progress.push(format!(
            "session lue dans {browser} ({profile})"
        ));

        let (tx, rx) = channel();
        let worker_tx = tx.clone();
        let ctx2 = ctx.clone();
        self.bridge.rx = Some(rx);
        self.bridge.progress.clear();
        // Nouvelle tentative : le « Copiée ✓ » de la précédente n'a plus de
        // sens, et laisser le libellé figé ferait croire à une copie fraîche.
        self.bridge_copied = false;
        self.bridge.state = BridgeState::Running;

        std::thread::spawn(move || {
            use std::io::{BufRead, BufReader};
            use std::process::{Command, Stdio};
            let child = Command::new(&python)
                .arg(&script)
                .arg("--out")
                .arg(&out)
                .arg("--port")
                .arg(port.to_string())
                .arg("--browser")
                .arg(format!("{}:{}", browser.to_lowercase(), profile))
                // La collecte précédente sert de référence : l'actualisation
                // s'arrête dès qu'une page entière est déjà connue, au lieu de
                // reparcourir 1 879 publications à chaque clic.
                .arg("--known")
                .arg(&reference)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();
            let mut child = match child {
                Ok(c) => c,
                Err(e) => {
                    let _ = worker_tx.send(BridgeMsg::Finished {
                        result: Err(format!("Lancement du pont impossible : {e}")),
                    });
                    ctx2.request_repaint();
                    return;
                }
            };
            // Les deux flux sont lus : le script écrit sa progression sur la
            // sortie standard et ses erreurs sur l'autre, et une erreur sans
            // contexte ne dit pas quoi corriger.
            let mut errors = String::new();
            if let Some(err) = child.stderr.take() {
                let mut buf = String::new();
                for line in BufReader::new(err).lines().map_while(Result::ok) {
                    buf.push_str(&line);
                    buf.push('\n');
                }
                errors = buf;
            }
            if let Some(outp) = child.stdout.take() {
                for line in BufReader::new(outp).lines().map_while(Result::ok) {
                    let _ = worker_tx.send(BridgeMsg::Line(line));
                    ctx2.request_repaint();
                }
            }
            let status = child.wait();
            let ok = status.map(|s| s.success()).unwrap_or(false);
            let result = if ok {
                // L'import se fait ici, dans le fil : il écrit le TSV et
                // recalcule les résumés, ce qui bloquerait l'interface.
                let mut store = crate::model::Store::load();
                match store.import_instagram_export(&out) {
                    Ok(imported) => {
                        let found = std::fs::read_to_string(&out)
                            .ok()
                            .and_then(|s| {
                                serde_json::from_str::<serde_json::Value>(&s).ok()
                            })
                            .and_then(|v| {
                                v.get("saved_saved_media")
                                    .and_then(|a| a.as_array())
                                    .map(|a| a.len())
                            })
                            .unwrap_or(imported);
                        // La référence doit CUMULER les collectes, pas les
                        // remplacer. Une actualisation s'arrête tôt : elle ne
                        // contient qu'une partie du catalogue. Écraser la
                        // référence avec ces 747 entrées ferait croire à la
                        // collecte suivante que 1 100 publications sont
                        // nouvelles, et elle repartirait pour vingt minutes.
                        merge_reference(&reference, &out);
                        Ok((found, imported))
                    }
                    Err(e) => Err(format!("Récupération faite, import impossible : {e}")),
                }
            } else {
                let msg = errors.trim().lines().last().unwrap_or("").to_string();
                Err(if msg.is_empty() {
                    "La récupération a échoué sans message.".to_string()
                } else {
                    msg
                })
            };
            let _ = worker_tx.send(BridgeMsg::Finished { result });
            ctx2.request_repaint();
        });
    }

    /// Absorbe les messages du pont et met à jour l'état affiché.
    pub fn pump_bridge(&mut self, ctx: &egui::Context) {
        let Some(rx) = &self.bridge.rx else { return };
        let mut incoming = Vec::new();
        while let Ok(msg) = rx.try_recv() {
            incoming.push(msg);
        }
        if incoming.is_empty() {
            if self.bridge.running() {
                ctx.request_repaint_after(Duration::from_millis(300));
            }
            return;
        }
        for msg in incoming {
            match msg {
                BridgeMsg::Line(l) => {
                    // La console du pont garde les 40 dernières lignes : un
                    // défilement de 1 845 publications en produit beaucoup, et
                    // les plus anciennes n'apprennent plus rien.
                    self.bridge.progress.push(l);
                    if self.bridge.progress.len() > 40 {
                        self.bridge.progress.remove(0);
                    }
                }
                BridgeMsg::Finished { result } => {
                    self.bridge.state = match result {
                        Ok((found, imported)) => {
                            // La bibliothèque a changé sur disque (le fil a
                            // rechargé son propre Store) : on relit, sinon
                            // l'affichage reste sur l'état d'avant.
                            self.store = Store::load();
                            BridgeState::Done { found, imported }
                        }
                        Err(e) => BridgeState::Failed(e),
                    };
                }
            }
        }
        ctx.request_repaint();
    }

    pub fn open_new(&mut self) {
        self.editor = Some(Draft::new());
    }

    pub fn open_edit(&mut self, id: u64) {
        if let Some(r) = self.store.reels.iter().find(|r| r.id == id) {
            self.editor = Some(Draft::from_reel(r));
        }
    }

    pub fn save_draft(&mut self, mut d: Draft) {
        if d.title.trim().is_empty() {
            d.error = Some("Donnez un titre au reel pour le retrouver facilement.".to_string());
            self.editor = Some(d);
            return;
        }
        let seconds: u32 = d
            .seconds
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse()
            .unwrap_or(0);
        let date = if date_from_iso(&d.date).is_some() {
            d.date.trim().to_string()
        } else {
            date_str(now_epoch())
        };
        let id = d.id.unwrap_or_else(|| {
            self.store.next_id += 1;
            self.store.next_id - 1
        });
        let mut reel = Reel {
            id,
            demo: false,
            title: d.title.trim().to_string(),
            author: d.author.trim().to_string(),
            url: d.url.trim().to_string(),
            theme: if d.theme.trim().is_empty() {
                "Non classé".to_string()
            } else {
                d.theme.trim().to_string()
            },
            date,
            seconds,
            transcript: d.transcript.trim().to_string(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: d.source.trim().to_string(),
            language: d.language.trim().to_string(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        };
        reel.refresh();
        self.store.upsert(reel);
        self.selected = Some(id);
        self.theme_filter = None;
        self.status_filter = StatusFilter::All;
        self.editor = None;
        self.toast(if self.store.reels.iter().any(|r| r.id == id && r.transcribed()) {
            "Reel enregistré et condensé."
        } else {
            "Reel enregistré. Ajoutez la transcription quand vous l'avez."
        });
    }

    fn handle_drops(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }
        let mut notes = 0;
        let mut reels = 0;
        let mut media: Vec<u64> = Vec::new();
        let mut last_error = None;
        for f in dropped {
            let path = f.path();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_lowercase());
            match ext.as_deref() {
                Some("txt") | Some("md") => match self.store.import_path(path, false) {
                    Ok(_) => notes += 1,
                    Err(e) => last_error = Some(e),
                },
                Some("json") => match self.store.import_instagram_export(path) {
                    Ok(n) => reels += n,
                    Err(e) => last_error = Some(e),
                },
                _ if crate::media::is_media(path) => match self.store.register_media(path) {
                    Ok(id) => media.push(id),
                    Err(e) => last_error = Some(e),
                },
                _ => {
                    last_error = Some(
                        "Déposez une vidéo (mp4, mov…), un fichier .txt, .md ou l'export JSON d'Instagram.".to_string(),
                    )
                }
            }
        }
        if !media.is_empty() {
            if self.transcriber.ready() {
                self.transcribe_many(media.clone(), ctx);
            } else {
                self.toast("Vidéo ajoutée. Moteur de transcription introuvable.");
            }
        }
        if !media.is_empty() {
            return;
        }
        if reels > 0 && notes > 0 {
            self.toast(format!("{notes} note(s) et {reels} reel(s) importés."));
        } else if reels > 0 {
            self.toast(format!(
                "{reels} reel(s) enregistré(s) importé(s). Ajoutez leur transcription."
            ));
        } else if notes > 0 {
            self.toast(format!("{notes} note(s) importée(s) et condensée(s)."));
        } else if let Some(e) = last_error {
            self.toast(format!("Import impossible : {e}"));
        }
    }

    fn maybe_auto_sync(&mut self, ctx: &egui::Context) {
        if self.last_due_check.elapsed() < Duration::from_secs(60) {
            ctx.request_repaint_after(Duration::from_secs(30));
            return;
        }
        self.last_due_check = Instant::now();
        if now_epoch() - self.store.last_sync >= DAY {
            let n = self.store.sync();
            if n > 0 {
                self.toast(format!(
                    "Actualisation quotidienne : {n} nouveau(x) reel(s) importé(s)."
                ));
            }
        }
        ctx.request_repaint_after(Duration::from_secs(60));
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if let Some(shot) = &mut self.shot {
            shot.frame = shot.frame.saturating_add(1);
            ctx.request_repaint();
            if shot.frame >= 120 && !shot.requested {
                shot.requested = true;
                let path = shot.path.clone();
                let ctx2 = ctx.clone();
                ctx.request_screenshot(move |image| {
                    save_png(&path, &image);
                    ctx2.send_viewport_cmd(egui::ViewportCommand::Close);
                });
            }
            if shot.frame > 700 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        } else {
            self.handle_drops(&ctx);
            self.maybe_auto_sync(&ctx);
            self.pump_jobs(&ctx);
            self.pump_bridge(&ctx);
            if self.batch_running || self.bridge.running() {
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }

        self.draw(ui);

        if let Some((_, at)) = &self.toast {
            if at.elapsed() > Duration::from_secs(4) {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }
    }
}

fn save_png(path: &Path, image: &egui::ColorImage) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let rgba: Vec<u8> = image.pixels.iter().flat_map(|p| p.to_array()).collect();
    let res = image::save_buffer_with_format(
        path,
        &rgba,
        image.size[0] as u32,
        image.size[1] as u32,
        image::ExtendedColorType::Rgba8,
        image::ImageFormat::Png,
    );
    if let Err(e) = res {
        eprintln!("ReelScope: impossible d'enregistrer la capture {path:?}: {e}");
    }
}

/// Ouvre le sélecteur de fichiers du système pour choisir une ou plusieurs
/// vidéos. macOS limite la sélection multiple à un appel, ce qui suffit.
pub fn pick_media_files() -> Vec<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        // Un seul appel AppleScript : sélection multiple, puis un chemin par
        // ligne en sortie. Les types couvrent vidéo et audio, car un reel peut
        // n'être qu'une piste sonore.
        let script = r#"set theFiles to choose file with prompt "Choisissez vos vidéos (reels enregistrés)" of type {"public.movie", "public.audio", "mp4", "mov", "m4a", "mp3"} with multiple selections allowed
set out to ""
repeat with f in theFiles
set out to out & POSIX path of f & linefeed
end repeat
return out"#;
        let out = std::process::Command::new("osascript")
            .args(["-e", script])
            .output()
            .ok();
        if let Some(out) = out {
            if out.status.success() {
                return String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .map(PathBuf::from)
                    .collect();
            }
        }
        return Vec::new();
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.OpenFileDialog; $f.Filter='Vidéos|*.mp4;*.mov;*.m4v;*.mkv;*.webm;*.mp3;*.m4a;*.wav|Tous|*.*'; $f.Multiselect=$true; if($f.ShowDialog() -eq 'OK'){ $f.FileNames -join \"`n\" }";
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .ok();
        if let Some(out) = out {
            return String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .map(PathBuf::from)
                .collect();
        }
        return Vec::new();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let out = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                "--multiple",
                "--title=Choisissez vos vidéos",
                "--separator=\n",
            ])
            .output()
            .ok();
        if let Some(out) = out {
            if out.status.success() {
                return String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(|l| l.trim().to_string())
                    .filter(|l| !l.is_empty())
                    .map(PathBuf::from)
                    .collect();
            }
        }
        return Vec::new();
    }
    #[allow(unreachable_code)]
    Vec::new()
}

pub fn pick_json_file() -> Option<PathBuf> {
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("osascript")
            .args([
                "-e",
                "POSIX path of (choose file with prompt \"Choisissez saved_posts.json\" of type {\"json\"})",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        };
    }
    #[cfg(target_os = "windows")]
    {
        let script = "Add-Type -AssemblyName System.Windows.Forms; $f=New-Object System.Windows.Forms.OpenFileDialog; $f.Filter='JSON (*.json)|*.json'; if($f.ShowDialog() -eq 'OK'){Write-Output $f.FileName}";
        let out = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output()
            .ok()?;
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        };
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let out = std::process::Command::new("zenity")
            .args([
                "--file-selection",
                "--title=Choisissez saved_posts.json",
                "--file-filter=*.json",
            ])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
        return if path.is_empty() {
            None
        } else {
            Some(PathBuf::from(path))
        };
    }
    #[allow(unreachable_code)]
    None
}

pub fn open_external(target: &str) {
    if target.trim().is_empty() {
        return;
    }
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(target).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", target])
        .spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let _ = std::process::Command::new("xdg-open").arg(target).spawn();
}

#[cfg(test)]
mod fusion_reference {
    use super::merge_reference;

    fn write(p: &std::path::Path, items: &[&str]) {
        let v: Vec<serde_json::Value> = items
            .iter()
            .map(|u| serde_json::json!({ "href": u }))
            .collect();
        std::fs::write(p, serde_json::json!({ "saved_saved_media": v }).to_string()).unwrap();
    }
    fn len(p: &std::path::Path) -> usize {
        let s = std::fs::read_to_string(p).unwrap();
        let v: serde_json::Value = serde_json::from_str(&s).unwrap();
        v["saved_saved_media"].as_array().unwrap().len()
    }

    #[test]
    fn la_reference_cumule_au_lieu_de_remplacer() {
        let dir = std::env::temp_dir().join(format!("ref-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("ref.json");
        let fresh = dir.join("new.json");
        write(&reference, &["https://www.instagram.com/p/AAA/"]);
        // Même reel sous une autre forme d'URL, plus un vrai nouveau.
        write(
            &fresh,
            &[
                "https://www.instagram.com/reel/AAA/",
                "https://www.instagram.com/p/BBB/",
            ],
        );
        merge_reference(&reference, &fresh);
        assert_eq!(len(&reference), 2, "AAA ne doit pas être dupliqué, BBB ajouté");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn une_collecte_vide_ne_detruit_rien() {
        let dir = std::env::temp_dir().join(format!("ref2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let reference = dir.join("ref.json");
        let fresh = dir.join("new.json");
        write(&reference, &["https://www.instagram.com/p/AAA/"]);
        write(&fresh, &[]);
        merge_reference(&reference, &fresh);
        assert_eq!(len(&reference), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
