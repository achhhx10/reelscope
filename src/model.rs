use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const DAY: i64 = 86_400;

// ---------- time helpers (UTC, enough for a local day-to-day tool) ----------

pub fn now_epoch() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as i64;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    ((if m <= 2 { y + 1 } else { y }) as i32, m, d)
}

pub fn ymd(secs: i64) -> (i32, u32, u32) {
    civil_from_days(secs.div_euclid(DAY))
}

pub fn date_str(secs: i64) -> String {
    let (y, m, d) = ymd(secs);
    format!("{y:04}-{m:02}-{d:02}")
}

const MONTHS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre",
    "octobre", "novembre", "décembre",
];
const MONTHS_SHORT: [&str; 12] = [
    "janv.", "févr.", "mars", "avr.", "mai", "juin", "juil.", "août", "sept.", "oct.", "nov.",
    "déc.",
];
const WEEKDAYS: [&str; 7] = ["dim.", "lun.", "mar.", "mer.", "jeu.", "ven.", "sam."];

pub fn weekday_short(secs: i64) -> &'static str {
    let days = secs.div_euclid(DAY);
    WEEKDAYS[(days + 4).rem_euclid(7) as usize]
}

pub fn french_date_long(secs: i64) -> String {
    let (y, m, d) = ymd(secs);
    format!(
        "{} {} {} {}",
        weekday_short(secs),
        d,
        MONTHS[(m - 1) as usize],
        y
    )
}

pub fn french_date_short(secs: i64) -> String {
    let (_, m, d) = ymd(secs);
    format!("{d} {}", MONTHS_SHORT[(m - 1) as usize])
}

pub fn date_from_iso(s: &str) -> Option<i64> {
    let mut it = s.trim().split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // days from civil (Hinnant)
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some((era * 146_097 + doe - 719_468) * DAY)
}

pub fn relative(secs: i64) -> String {
    let now = now_epoch();
    let diff = now - secs;
    if diff < 0 {
        let f = -diff;
        if f < 3600 {
            return format!("dans {} min", (f / 60).max(1));
        }
        return format!("dans {} h", f / 3600);
    }
    if diff < 120 {
        "à l'instant".to_string()
    } else if diff < 3600 {
        format!("il y a {} min", diff / 60)
    } else if diff < DAY {
        format!("il y a {} h", diff / 3600)
    } else if diff < 2 * DAY {
        "hier".to_string()
    } else {
        format!("il y a {} j", diff / DAY)
    }
}

pub fn until_next_sync(last_sync: i64) -> String {
    let remaining = last_sync + DAY - now_epoch();
    if remaining <= 0 {
        "dès maintenant".to_string()
    } else if remaining < 3600 {
        format!("dans {} min", (remaining / 60).max(1))
    } else {
        format!("dans {} h", remaining / 3600)
    }
}

// ---------- text tools ----------

const STOPWORDS: &[&str] = &[
    "alors", "au", "aucun", "aussi", "autre", "aux", "avec", "avoir", "beaucoup", "bien",
    "car", "ce", "cela", "ces", "cet", "cette", "ceux", "chaque", "chez", "comme", "comment",
    "dans", "de", "des", "du", "elle", "elles", "en", "encore", "entre", "est", "et", "eu",
    "fait", "faire", "fois", "font", "hors", "ici", "il", "ils", "je", "juste", "la", "le",
    "les", "leur", "leurs", "lui", "mais", "mal", "même", "mes", "moi", "mon", "ne", "nos",
    "notre", "nous", "on", "ont", "ou", "où", "par", "parce", "pas", "peu", "peut", "plus",
    "pour", "pourquoi", "quand", "que", "quel", "quelle", "qui", "sa", "sans", "se", "sera",
    "ses", "si", "son", "sont", "sur", "ta", "te", "tes", "toi", "ton", "toujours", "tout",
    "tous", "trop", "tu", "un", "une", "vos", "votre", "vous", "y", "été", "être", "c'est",
    "n'est", "qu'il", "qu'on", "d'un", "d'une", "l'un", "l'une", "aujourd'hui", "très",
    "après", "avant", "heure", "heures", "souvent", "pendant", "depuis", "vers", "moins",
    "mieux", "ainsi", "déjà", "puis", "donc", "aussi", "encore", "toujours", "parfois",
    "beaucoup", "presque", "environ", "surtout", "enfin", "ensuite", "alors", "quand",
    "trois", "deux", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "premier",
    "première", "deuxième", "troisième", "dernier", "dernière", "cent", "mille",
    "the", "and", "for", "you", "your", "with", "that", "this", "from", "have", "has", "was",
    "were", "will", "would", "can", "could", "should", "about", "into", "than", "then",
    "them", "they", "their", "there", "here", "what", "when", "where", "which", "who", "how",
    "why", "not", "are", "but", "all", "any", "our", "out", "one", "two", "too", "very",
];

pub fn words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 2)
        .map(|w| w.to_string())
        .collect()
}

pub fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

pub fn reading_minutes(text: &str) -> usize {
    (word_count(text) / 190).max(1)
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for c in text.chars() {
        if c == '\r' {
            continue;
        }
        cur.push(c);
        if matches!(c, '.' | '!' | '?' | '…') {
            let s = cur.trim();
            if s.chars().count() > 2 {
                out.push(s.to_string());
            }
            cur.clear();
        } else if c == '\n' {
            let s = cur.trim();
            if s.chars().count() > 2 {
                out.push(s.to_string());
            }
            cur.clear();
        }
    }
    let s = cur.trim();
    if s.chars().count() > 2 {
        out.push(s.to_string());
    }
    // Une transcription automatique n'a souvent aucune ponctuation forte :
    // le texte entier arrive comme une seule phrase de quatre cents
    // caractères, impossible à condenser. On redécoupe alors les phrases trop
    // longues sur les virgules et les points-virgules, qui marquent les
    // articulations réelles du discours.
    out.into_iter().flat_map(|s| split_long(&s, 190)).collect()
}

/// Découpe une phrase trop longue aux virgules, en respectant un minimum de
/// longueur pour ne pas produire de fragments d'un mot.
fn split_long(sentence: &str, max: usize) -> Vec<String> {
    if sentence.chars().count() <= max {
        return vec![sentence.to_string()];
    }
    let mut pieces = Vec::new();
    let mut cur = String::new();
    for part in sentence.split_inclusive([',', ';', ':']) {
        cur.push_str(part);
        if cur.chars().count() >= max / 2 {
            let t = cur.trim().trim_end_matches([',', ';']).trim();
            if t.chars().count() > 12 {
                pieces.push(format!("{t}."));
            }
            cur.clear();
        }
    }
    let rest = cur.trim().trim_end_matches([',', ';']).trim();
    if rest.chars().count() > 12 {
        pieces.push(format!("{rest}."));
    } else if let Some(last) = pieces.last_mut() {
        // Un reste trop court se rattache à la phrase précédente.
        last.push(' ');
        last.push_str(rest);
    }
    if pieces.is_empty() {
        vec![sentence.to_string()]
    } else {
        pieces
    }
}

pub fn ellipsis(s: &str, max: usize) -> String {
    let clean = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if clean.chars().count() <= max {
        clean
    } else {
        let mut t: String = clean.chars().take(max.saturating_sub(1)).collect();
        t.push('…');
        t
    }
}

pub fn keywords(text: &str, max: usize) -> Vec<String> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for w in words(text) {
        if w.chars().count() < 4 || STOPWORDS.contains(&w.as_str()) || w.chars().all(|c| c.is_numeric()) {
            continue;
        }
        *counts.entry(w).or_insert(0) += 1;
    }
    let mut items: Vec<(String, usize)> = counts.into_iter().filter(|(_, n)| *n >= 2).collect();
    items.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out = Vec::new();
    for (w, _) in items {
        if out.iter().any(|x: &String| x == &w) {
            continue;
        }
        let mut chars = w.chars();
        let cap = match chars.next() {
            Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
            None => continue,
        };
        out.push(cap);
        if out.len() >= max {
            break;
        }
    }
    out
}

// ---------- thematic classification ----------

/// Réduit un texte à des mots comparables : minuscules, sans accents, sans
/// ponctuation. Sans cette normalisation, « Productivité » ne reconnaissait pas
/// « productivite » et « Santé » ne reconnaissait pas « sante » — c'est l'une
/// des raisons pour lesquelles une grande partie des reels restait « À classer ».
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last_space = true;
    for raw in text.chars() {
        let lower: String = raw.to_lowercase().collect();
        for c in lower.chars() {
            let base = match c {
                'à' | 'á' | 'â' | 'ã' | 'ä' | 'å' | 'ā' | 'ă' | 'ą' => 'a',
                'ç' | 'ć' | 'č' => 'c',
                'è' | 'é' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
                'ì' | 'í' | 'î' | 'ï' | 'ī' | 'į' => 'i',
                'ñ' | 'ń' | 'ň' => 'n',
                'ò' | 'ó' | 'ô' | 'õ' | 'ö' | 'ø' | 'ō' | 'ő' => 'o',
                'ù' | 'ú' | 'û' | 'ü' | 'ū' | 'ů' | 'ű' => 'u',
                'ý' | 'ÿ' => 'y',
                'ś' | 'š' | 'ş' => 's',
                'ź' | 'ż' | 'ž' => 'z',
                'ł' => 'l',
                'đ' | 'ď' => 'd',
                'ť' | 'ţ' => 't',
                'ř' => 'r',
                'ğ' => 'g',
                'æ' => 'a',
                'œ' => 'o',
                other => other,
            };
            if base.is_alphanumeric() {
                out.push(base);
                last_space = false;
            } else if !last_space {
                out.push(' ');
                last_space = true;
            }
        }
    }
    out.trim_end().to_string()
}

/// Vocabulaire de classement. Chaque thématique gagne des points quand ses
/// mots apparaissent dans la transcription ; la plus forte l'emporte. Ce n'est
/// pas de l'intelligence artificielle, c'est une règle lisible : on peut
/// expliquer à la personne pourquoi un réel a atterri dans « Sommeil ».
///
/// Les listes sont volontairement larges : une veille Instagram parle rarement
/// en mots-clés isolés. La comparaison se fait mot entier après `fold`, donc
/// « sport » ne se déclenche pas sur « transport », et les accents sont
/// ignorés des deux côtés.
const THEME_WORDS: &[(&str, &[&str])] = &[
    (
        "Tech & IA",
        &[
            "code", "coding", "coder", "claude", "gpt", "chatgpt", "openai", "llm", "llms",
            "agent", "agents", "skill", "skills", "github", "repo", "repos", "python",
            "javascript", "typescript", "api", "prompt", "prompts", "automatisation",
            "automatiser", "automatique", "autopilot", "nocode", "saas", "app", "application",
            "logiciel", "software", "developpeur", "developer", "programmation", "programme",
            "ordinateur", "laptop", "ia", "intelligence", "artificielle", "blender",
            "plugin", "extension", "navigateur", "browser", "website", "website", "html",
            "css", "sql", "donnees", "database", "serveur", "server", "cloud", "docker",
            "git", "terminal", "tech", "technologie", "numerique", "digital", "pixel",
            "cursor", "vibe", "openship", "clia", "notion", "obsidian", "chatbot", "modele",
        ],
    ),
    (
        "Création",
        &[
            "video", "videos", "filmer", "tournage", "montage", "camera", "cadrage",
            "lumiere", "eclairage", "micro", "audio", "reel", "reels", "instagram", "tiktok",
            "contenu", "content", "createur", "creatrice", "creator", "publier", "publication",
            "stories", "audience", "abonnes", "followers", "engagement", "viral",
            "storytelling", "scenario", "creatif", "creative", "design", "graphisme", "photo",
            "photographie", "thumbnail", "miniature", "accroche", "hook", "transition",
            "edition", "editer", "capcut", "premiere", "davinci", "film", "youtube", "chaine",
            "vertical", "format", "algorithme",
        ],
    ),
    (
        "Nutrition",
        &[
            "manger", "aliment", "aliments", "alimentation", "proteine", "proteines",
            "glucide", "glucides", "sucre", "calorie", "calories", "repas", "cuisine",
            "regime", "vitamine", "vitamines", "legume", "legumes", "assiette", "jeune",
            "jeuner", "cafe", "hydratation", "fibres", "omega", "gras", "graisse",
            "cholesterol", "digestion", "intestin", "microbiote", "magnesium", "calcium",
            "vegan", "vegetarien", "viande", "poisson", "oeuf", "oeufs", "avocat", "huile",
            "olive", "pain", "pate", "pates", "riz", "quinoa", "salade", "soupe", "fruit",
            "fruits", "legumineuse", "legumineuses",
        ],
    ),
    (
        "Sommeil",
        &[
            "sommeil", "dormir", "dort", "nuit", "coucher", "reveil", "reveiller",
            "insomnie", "oreiller", "matelas", "melatonine", "fatigue", "sieste",
            "cauchemar", "endormir", "endormissement", "circadien", "repos", "somnifere",
            "cafeine", "dormeur", "ronflement", "apnee",
        ],
    ),
    (
        "Productivité",
        &[
            "productivite", "organisation", "tache", "taches", "priorite", "priorites",
            "focus", "concentration", "habitude", "habitudes", "routine", "agenda",
            "planifier", "procrastination", "efficace", "efficacite", "methode", "objectif",
            "objectifs", "todo", "checklist", "calendrier", "pomodoro", "desencombrer",
            "ranger", "discipline", "noter", "carnet", "journal",
        ],
    ),
    (
        "Business",
        &[
            "client", "clients", "entreprise", "business", "vente", "vendre", "marche",
            "prix", "facturer", "freelance", "entrepreneur", "strategie", "marketing",
            "offre", "contrat", "revenu", "revenus", "argent", "investir", "budget",
            "prospect", "prospection", "negociation", "marge", "benefice", "benefices",
            "croissance", "produit", "produits", "concurrence", "positionnement", "closing",
            "pipeline", "crm", "devis", "tarif", "commercial", "b2b", "b2c", "conversion",
            "funnel", "leads", "acquisition", "abonnement",
        ],
    ),
    (
        "Santé",
        &[
            "sante", "corps", "sport", "marche", "marcher", "muscle", "muscles", "blessure",
            "medecin", "stress", "anxiete", "respiration", "posture", "dos", "courir",
            "course", "fitness", "yoga", "etirement", "etirements", "energie", "recuperation",
            "douleur", "douleurs", "genou", "epaule", "mobilite", "cardio", "musculation",
            "poids", "ventre", "abdominal", "mental", "bienetre", "sommeil", "souffle",
        ],
    ),
    (
        "Finance",
        &[
            "epargne", "impot", "impots", "retraite", "banque", "credit", "placement",
            "placements", "bourse", "crypto", "assurance", "dette", "dettes", "salaire",
            "passif", "interets", "dividende", "etf", "action", "actions", "immobilier",
            "investissement", "depense", "depenses", "fiscalite", "pilier", "pilier3", "lpp",
            "avs", "fortune", "patrimoine",
        ],
    ),
    (
        "Cuisine",
        &[
            "recette", "recettes", "cuisson", "four", "ingredient", "ingredients", "plat",
            "plats", "dessert", "sauce", "epice", "epices", "poele", "gateau", "gateaux",
            "patisserie", "bouillon", "mijoter", "cocotte", "farine", "beurre", "creme",
            "sel", "poivre", "ail", "oignon", "tomate", "fromage", "poulet", "boeuf",
            "agneau", "aperitif", "batch",
        ],
    ),
    (
        "Apprentissage & Carrière",
        &[
            "apprendre", "apprentissage", "formation", "etudier", "etude", "etudes", "ecole",
            "universite", "diplome", "examen", "concours", "entretien", "embauche", "cv",
            "lettre", "motivation", "recrutement", "recruteur", "candidature", "carriere",
            "emploi", "travail", "job", "poste", "metier", "competence", "competences",
            "progression", "promotion", "reconversion", "stage", "experience", "portfolio",
            "linkedin", "linkedin",
        ],
    ),
    (
        "Relations & Communication",
        &[
            "relation", "relations", "couple", "amour", "ami", "amis", "famille", "enfant",
            "enfants", "parent", "parents", "communication", "parler", "conversation",
            "ecouter", "dialogue", "conflit", "dispute", "limite", "limites", "respect",
            "confiance", "social", "empathie", "emotion", "emotions", "sentiment",
            "sentiments", "seduction", "rencard", "rupture", "mariage",
        ],
    ),
];

/// Anciens noms de thématiques qui faisaient doublon. Ils sont ramenés à la
/// thématique unique correspondante : « Santé » et « Santé & Corps » séparaient
/// artificiellement la même veille en deux colonnes.
pub fn canonical_theme(name: &str) -> String {
    match name.trim() {
        "Création de contenu" => "Création".to_string(),
        "Santé & Corps" => "Santé".to_string(),
        "Business & Vente" => "Business".to_string(),
        "Argent & Investissement" => "Finance".to_string(),
        other => other.to_string(),
    }
}

/// Nombre minimal de mots différents du vocabulaire qu'un texte doit contenir
/// pour être classé — sauf si l'un d'eux est un mot long et sans ambiguïté
/// (« sommeil », « productivité »). Un seul mot croisé court (« action »,
/// « app ») suffisait à envoyer un reel dans une thématique au hasard ; un mot
/// technique de six lettres ou plus, lui, est une vraie signature.
const MIN_THEME_HITS: usize = 2;
const STRONG_WORD_LEN: usize = 6;

/// Choisit la thématique dominante d'un texte. `None` quand le texte n'a pas
/// assez de vocabulaire concordant : mieux vaut laisser « À classer » et le
/// dire, qu'inventer une thématique pour remplir une colonne.
pub fn classify_theme(text: &str) -> Option<String> {
    if text.trim().is_empty() {
        return None;
    }
    let folded = format!(" {} ", fold(text));
    let mut tokens: BTreeMap<&str, usize> = BTreeMap::new();
    for w in folded.split_whitespace() {
        *tokens.entry(w).or_insert(0) += 1;
    }
    let mut best: Option<(String, usize)> = None;
    for (theme, dict) in THEME_WORDS {
        let mut score = 0;
        let mut distinct = 0;
        let mut strong = false;
        // Compte les occurrences, mais deux au maximum par mot : un tic de
        // langage répété ne doit pas décider seul du classement.
        for w in *dict {
            if let Some(n) = tokens.get(w) {
                score += (*n).min(2);
                distinct += 1;
                if w.chars().count() >= STRONG_WORD_LEN {
                    strong = true;
                }
            }
        }
        if distinct == 0 || (distinct < MIN_THEME_HITS && !strong) {
            continue;
        }
        match &best {
            Some((_, s)) if *s >= score => {}
            _ => best = Some((theme.to_string(), score)),
        }
    }
    best.map(|(t, _)| canonical_theme(&t))
}

/// Vrai quand le texte ne dit rien d'exploitable : sous-titres de plateforme,
/// mention « musique », onomatopées. Ces reels ne doivent pas être présentés
/// comme une information classée — ils sont du bruit, et le tableau de bord le
/// dit au lieu de gonfler les chiffres.
pub fn is_boilerplate(text: &str) -> bool {
    let folded = fold(text);
    if folded.split_whitespace().count() < 4 {
        return true;
    }
    const NOISE: &[&str] = &[
        "sous titres realises par la communaute d amara",
        "sous titres realises par amara",
        "sous titres realises par la communaute amara",
        "sous titres par amara",
        "musique",
        "sous titre",
        "sous titres",
        "amara org",
        "traduction",
    ];
    let short = folded.split_whitespace().count() < 22;
    if short && NOISE.iter().any(|n| folded.contains(n)) {
        return true;
    }
    // Une transcription qui répète le même mot (souvent le moteur qui boucle
    // sur une musique) n'apporte aucune information.
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for w in folded.split_whitespace() {
        if w.chars().count() >= 3 {
            *counts.entry(w).or_insert(0) += 1;
        }
    }
    let total: usize = counts.values().sum();
    counts
        .values()
        .map(|n| *n)
        .max()
        .map(|m| total >= 6 && m * 2 > total)
        .unwrap_or(false)
}

fn ranked_sentences(text: &str) -> Vec<(usize, f32, String)> {
    let sents = sentences(text);
    let mut freq: BTreeMap<String, usize> = BTreeMap::new();
    for w in words(text) {
        if STOPWORDS.contains(&w.as_str()) || w.chars().count() < 4 {
            continue;
        }
        *freq.entry(w).or_insert(0) += 1;
    }
    let mut ranked = Vec::new();
    for (i, s) in sents.iter().enumerate() {
        let toks: Vec<String> = words(s)
            .into_iter()
            .filter(|w| !STOPWORDS.contains(&w.as_str()))
            .collect();
        if toks.len() < 4 {
            continue;
        }
        let mut score = 0.0f32;
        for t in &toks {
            score += *freq.get(t).unwrap_or(&0) as f32;
        }
        score /= (toks.len() as f32).sqrt();
        if i == 0 {
            score *= 1.08;
        }
        ranked.push((i, score, s.clone()));
    }
    ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    ranked
}

pub fn summarize(text: &str, max_sentences: usize) -> String {
    let clean = text.trim();
    if clean.is_empty() {
        return String::new();
    }
    let ranked = ranked_sentences(clean);
    if ranked.is_empty() {
        return ellipsis(clean, 320);
    }
    let mut picked: Vec<(usize, String)> = ranked
        .iter()
        .take(max_sentences.max(1))
        .map(|(i, _, s)| (*i, s.clone()))
        .collect();
    picked.sort_by_key(|(i, _)| *i);
    // Les phrases sont recollées après avoir perdu leur séparateur : on
    // remet une majuscule au début de chacune et on évite « .. » quand la
    // phrase d'origine finissait déjà par un point.
    let joined = picked
        .into_iter()
        .map(|(_, s)| {
            let t = s.trim();
            let mut chars = t.chars();
            match chars.next() {
                Some(c) if c.is_uppercase() => t.to_string(),
                Some(c) => c.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    joined.trim_end_matches('.').to_string() + "."
}

pub fn key_points(text: &str, max: usize) -> Vec<String> {
    let all = sentences(text);
    // Un texte si court que le résumé le contient déjà n'a pas de « points
    // clés » séparés : les répéter une seconde fois ne fait qu'allonger le
    // compte rendu sans rien ajouter.
    if all.len() <= 3 {
        return Vec::new();
    }
    let summary = summarize(text, 3);
    let norm = |s: &str| {
        s.chars()
            .filter(|c| c.is_alphanumeric() || *c == ' ')
            .collect::<String>()
            .to_lowercase()
    };
    let summary_set: Vec<String> = sentences(&summary).iter().map(|s| norm(s)).collect();
    ranked_sentences(text)
        .into_iter()
        .filter(|(_, _, s)| {
            let n = norm(s);
            !summary_set.iter().any(|x| *x == n)
        })
        .take(max)
        .map(|(_, _, s)| s)
        .collect()
}

pub fn first_sentence(text: &str) -> String {
    sentences(text)
        .into_iter()
        .next()
        .unwrap_or_else(|| ellipsis(text, 160))
}

// ---------- data ----------

#[derive(Clone, Debug)]
pub struct Reel {
    pub id: u64,
    pub demo: bool,
    pub title: String,
    pub author: String,
    pub url: String,
    pub theme: String,
    pub date: String,
    pub seconds: u32,
    pub transcript: String,
    pub summary: String,
    pub points: Vec<String>,
    pub tags: Vec<String>,
    /// L'utilisateur a marqué ce réel comme lu.
    ///
    /// Sur une bibliothèque de 1 845 entrées, savoir ce qu'on a déjà vu est la
    /// première chose dont on a besoin — sans ça, on relit les mêmes et on
    /// n'atteint jamais le reste. Persisté en 11e colonne du TSV ; les fichiers
    /// antérieurs n'en ont que 10 et sont relus avec `seen = false`.
    pub seen: bool,
    /// Fichier vidéo ou audio d'origine, quand le réel vient d'un fichier.
    /// Persisté en 12e colonne ; vide pour les reels ajoutés à la main.
    pub source: String,
    /// Langue reconnue par le moteur de transcription (« fr », « en »…), ou
    /// vide quand le texte a été collé à la main.
    pub language: String,
    /// Collection Instagram d'origine (« Recettes », « Tech », …), vide quand
    /// le réel n'est dans aucune collection nommée. Persisté en 15e colonne.
    ///
    /// Sans ce champ, le nom de la collection atterrissait dans l'auteur :
    /// des centaines de réels s'appelaient « Reel de @toutes », et rien ne
    /// permettait de retrouver une collection précise. C'est justement ce que
    /// la collecte par collection rend possible.
    pub collection: String,
    /// Raison pour laquelle ce reel ne peut pas être transcrit (photo,
    /// carrousel, musique seule). Persisté en 14e colonne.
    ///
    /// Sans ce champ, une actualisation quotidienne retenterait indéfiniment
    /// les mêmes publications sans parole, en consommant du réseau pour rien.
    pub skip: String,
    /// Titre lisible, calculé une fois dans `refresh()`.
    ///
    /// Ce champ est dérivé, pas persisté. Sans lui, l'interface découpait le
    /// résumé en phrases pour chacun des ~1 900 reels à chaque image : la
    /// fenêtre ne peignait plus assez vite pour terminer sa première capture.
    pub(crate) short_title: String,
    /// Le texte ne contient que du bruit, calculé une fois dans `refresh()`.
    pub(crate) noise: bool,
}

impl Reel {
    pub fn transcribed(&self) -> bool {
        !self.transcript.trim().is_empty()
    }

    /// Vrai quand le texte vient du moteur de transcription (et non d'un
    /// copier-coller) : l'interface peut alors dire « transcrit
    /// automatiquement » plutôt que de laisser croire à une saisie manuelle.
    pub fn auto_transcribed(&self) -> bool {
        !self.language.trim().is_empty() && self.transcribed()
    }

    /// Le texte transcrit ne contient que du bruit (sous-titres de plateforme,
    /// onomatopées, musique). Il ne doit pas compter comme une information.
    pub fn noisy(&self) -> bool {
        self.transcribed() && self.noise
    }

    /// Titre à afficher. L'import Instagram ne donne pas de légende : des
    /// centaines de reels s'appelaient donc tous « Reel de @tous », impossibles
    /// à distinguer dans une liste. Dès qu'une transcription existe, on montre
    /// ce qu'elle dit au lieu de l'étiquette vide.
    pub fn display_title(&self) -> String {
        if self.short_title.is_empty() {
            self.title.clone()
        } else {
            self.short_title.clone()
        }
    }

    fn compute_short_title(&self) -> String {
        let generic = self.title.trim().is_empty()
            || self.title.starts_with("Reel de @")
            || self.title.starts_with("Reel ")
            || self.title == "Reel enregistré";
        if generic && self.transcribed() && !self.noise {
            let source = if self.summary.trim().is_empty() {
                &self.transcript
            } else {
                &self.summary
            };
            let first = first_sentence(source);
            let clean = first.trim_end_matches(['.', '!', '?', '…']).trim();
            if clean.chars().count() >= 12 {
                return ellipsis(clean, 96);
            }
        }
        if generic {
            // Sans texte, on n'a rien à montrer du contenu — mais le code de la
            // publication, lui, existe. « Reel de @toutes » apparaissait 1 700
            // fois à l'identique ; le code rend chaque ligne reconnaissable.
            if let Some(code) = self.url.trim_end_matches('/').rsplit('/').next() {
                if code.chars().count() >= 5
                    && code
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    let who = self.author.trim().trim_start_matches('@');
                    return if who.is_empty() || who.eq_ignore_ascii_case("Instagram") {
                        format!("Publication {code}")
                    } else {
                        format!("@{who} · {code}")
                    };
                }
            }
        }
        self.title.clone()
    }

    pub fn refresh(&mut self) {
        // Les anciens noms en doublon (« Santé & Corps ») sont ramenés au nom
        // unique avant tout calcul, sinon la même veille reste coupée en deux.
        self.theme = canonical_theme(&self.theme);
        self.summary = summarize(&self.transcript, 3);
        self.points = key_points(&self.transcript, 3);
        self.tags = keywords(&self.transcript, 6);
        self.noise = self.transcribed() && is_boilerplate(&self.transcript);
        // Le classement par thématique se fait tout seul dès qu'un texte
        // existe, sauf si l'utilisateur a déjà choisi une thématique lui-même.
        if self.transcribed()
            && !self.noise
            && (self.theme.trim().is_empty()
                || self.theme == "À classer"
                || self.theme == "Non classé")
        {
            if let Some(t) = classify_theme(&self.transcript) {
                self.theme = t;
            }
        }
        self.short_title = self.compute_short_title();
    }

    pub fn epoch(&self) -> i64 {
        date_from_iso(&self.date).unwrap_or(0)
    }
}

/// Résultat d'une actualisation, résumé en chiffres pour l'affichage et la
/// ligne de commande.
#[derive(Clone, Debug, Default)]
pub struct RefreshReport {
    pub registered: usize,
    pub transcribed: usize,
    pub failed: usize,
    /// Échecs sans gravité : publications sans audio (photos, carrousels).
    pub skipped: usize,
    pub engine_missing: bool,
    /// L'actualisation s'est arrêtée avant d'avoir tenté tous les liens :
    /// Instagram refusait les accès anonymes. L'interface le dit au lieu de
    /// laisser croire que la file est vide.
    pub url_budget_exhausted: bool,
    pub report: Option<PathBuf>,
    /// Catalogue d'outils réécrit par la même passe.
    pub tools_report: Option<PathBuf>,
    pub errors: Vec<String>,
}

impl RefreshReport {
    pub fn summary(&self) -> String {
        if self.engine_missing {
            return "Moteur de transcription introuvable : les vidéos ont été enregistrées sans texte."
                .to_string();
        }
        let mut parts = Vec::new();
        if self.registered > 0 {
            parts.push(format!("{} vidéo(s) ou note(s) ajoutée(s)", self.registered));
        }
        if self.transcribed > 0 {
            parts.push(format!("{} transcrite(s)", self.transcribed));
        }
        if self.failed > 0 {
            parts.push(format!("{} sans texte", self.failed));
        }
        if parts.is_empty() && self.url_budget_exhausted {
            return "Aucune nouveauté traitée. Instagram a refusé les liens anonymes : \
                    l'actualisation s'est arrêtée d'elle-même pour ne pas tourner \
                    pendant des heures. Déposez les vidéos dans la boîte de dépôt."
                .to_string();
        }
        if parts.is_empty() {
            "Rien de neuf aujourd'hui.".to_string()
        } else {
            parts.join(" · ")
        }
    }
}

#[derive(Clone, Debug)]
pub struct SyncRun {
    pub epoch: i64,
    pub imported: usize,
}

#[derive(Clone, Debug)]
pub struct Store {
    pub reels: Vec<Reel>,
    pub last_sync: i64,
    pub next_id: u64,
    /// Catalogue d'outils mémorisé.
    ///
    /// Sans ce cache, chaque image (soixante par seconde) repassait sur les
    /// 1 300 transcriptions pour reconstruire le catalogue : l'écran Outils
    /// devenait inutilisable dès que l'extraction s'est mise à lire le texte
    /// en profondeur. La clé est (nombre de reels, somme des longueurs de
    /// transcript) : elle change dès qu'un réel est ajouté ou transcrit, et ne
    /// coûte qu'un parcours d'addition.
    tools_cache: std::cell::RefCell<Option<(u64, usize, Vec<crate::tools::ToolEntry>)>>,
    pub log: Vec<SyncRun>,
    pub data_path: PathBuf,
    pub inbox: PathBuf,
}

fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn data_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        home().join("Library/Application Support/ReelScope")
    }
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(home)
            .join("ReelScope")
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        home().join(".local/share/reelscope")
    }
}

impl Store {
    pub fn load() -> Self {
        let dir = data_dir();
        let data_path = dir.join("reelscope.tsv");
        let mut store = Store {
            reels: Vec::new(),
            last_sync: now_epoch() - 3 * 3600,
            next_id: 1,
            tools_cache: std::cell::RefCell::new(None),
            log: Vec::new(),
            data_path: data_path.clone(),
            inbox: dir.join("boite-de-depot"),
        };
        let mut loaded = false;
        if let Ok(text) = fs::read_to_string(&data_path) {
            loaded = store.parse(&text);
        }
        if !loaded {
            store.seed();
        }
        for r in &mut store.reels {
            r.refresh();
        }
        store.next_id = store.reels.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        store.save();
        store
    }

    fn parse(&mut self, text: &str) -> bool {
        let mut lines = text.lines();
        if lines.next() != Some("REELSCOPE1") {
            return false;
        }
        for line in lines {
            let p: Vec<&str> = line.split('\t').collect();
            match p.first() {
                Some(&"REEL") if p.len() >= 10 => {
                    let transcript = unesc(p[9]);
                    self.reels.push(Reel {
                        id: p[1].parse().unwrap_or(0),
                        demo: p[2] == "1",
                        date: unesc(p[3]),
                        author: unesc(p[4]),
                        theme: unesc(p[5]),
                        title: unesc(p[6]),
                        url: unesc(p[7]),
                        seconds: p[8].parse().unwrap_or(0),
                        transcript,
                        summary: String::new(),
                        points: Vec::new(),
                        tags: Vec::new(),
                        // 11e colonne absente dans les fichiers antérieurs :
                        // un réel non marqué est simplement « non vu ».
                        seen: p.get(10).map(|v| *v == "1").unwrap_or(false),
                        source: p.get(11).map(|v| unesc(v)).unwrap_or_default(),
                        language: p.get(12).map(|v| unesc(v)).unwrap_or_default(),
                        skip: p.get(13).map(|v| unesc(v)).unwrap_or_default(),
                        collection: p.get(14).map(|v| unesc(v)).unwrap_or_default(),
                        short_title: String::new(),
                        noise: false,
                    });
                }
                Some(&"SYNC") if p.len() >= 3 => {
                    self.last_sync = p[1].parse().unwrap_or(self.last_sync);
                }
                Some(&"LOG") if p.len() >= 3 => {
                    self.log.push(SyncRun {
                        epoch: p[1].parse().unwrap_or(0),
                        imported: p[2].parse().unwrap_or(0),
                    });
                }
                _ => {}
            }
        }
        true
    }

    pub fn save(&self) {
        if let Some(dir) = self.data_path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        // Fusion avec l'état sur disque avant d'écrire.
        //
        // Un processus long (transcription d'une trentaine de liens) charge le
        // store une fois puis sauvegarde à la fin. Entre-temps, une
        // actualisation peut avoir importé des reels : réécrire la copie
        // mémoire les effaçait — 139 réels perdus pour cette raison. On relit
        // donc le disque et on réintègre tout reel absent de la copie mémoire.
        // Les modifications portées par cette copie (textes transcrits, skip,
        // collection) restent prioritaires : c'est le travail qu'on vient de
        // faire.
        let mut reels = self.reels.clone();
        if let Ok(text) = fs::read_to_string(&self.data_path) {
            let mut disk = Store {
                reels: Vec::new(),
                last_sync: self.last_sync,
                next_id: self.next_id,
                tools_cache: std::cell::RefCell::new(None),
                log: Vec::new(),
                data_path: self.data_path.clone(),
                inbox: self.inbox.clone(),
            };
            if disk.parse(&text) {
                let known: std::collections::HashSet<u64> =
                    reels.iter().map(|r| r.id).collect();
                for r in disk.reels {
                    if !known.contains(&r.id) {
                        reels.push(r);
                    }
                }
            }
        }
        let mut out = String::from("REELSCOPE1\n");
        out.push_str(&format!("SYNC\t{}\t0\n", self.last_sync));
        for r in &reels {
            out.push_str(&format!(
                "REEL\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                r.id,
                if r.demo { 1 } else { 0 },
                esc(&r.date),
                esc(&r.author),
                esc(&r.theme),
                esc(&r.title),
                esc(&r.url),
                r.seconds,
                esc(&r.transcript),
                if r.seen { 1 } else { 0 },
                esc(&r.source),
                esc(&r.language),
                esc(&r.skip),
                esc(&r.collection)
            ));
        }
        for l in self.log.iter().rev().take(20).rev() {
            out.push_str(&format!("LOG\t{}\t{}\n", l.epoch, l.imported));
        }
        let tmp = self.data_path.with_extension("tsv.tmp");
        if fs::write(&tmp, out).is_ok() {
            let _ = fs::rename(&tmp, &self.data_path);
        }
    }

    /// Répartition par collection Instagram, triée par nombre décroissant.
    ///
    /// Un réel peut appartenir à plusieurs collections : il est compté dans
    /// chacune. La clé vide compte les réels hors collection.
    pub fn collections(&self) -> Vec<(String, usize)> {
        let mut map: BTreeMap<String, usize> = BTreeMap::new();
        for r in &self.reels {
            let names: Vec<&str> = r
                .collection
                .split('|')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            if names.is_empty() {
                *map.entry(String::new()).or_insert(0) += 1;
            } else {
                for n in names {
                    *map.entry(n.to_string()).or_insert(0) += 1;
                }
            }
        }
        let mut v: Vec<(String, usize)> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    /// Détail d'une collection : ses réels, et combien ont déjà un texte.
    pub fn collection_detail(&self, name: &str) -> (Vec<&Reel>, usize) {
        let mut reels: Vec<&Reel> = self
            .reels
            .iter()
            .filter(|r| r.collection.split('|').any(|c| c.trim() == name))
            .collect();
        reels.sort_by(|a, b| b.epoch().cmp(&a.epoch()).then(b.id.cmp(&a.id)));
        let with_text = reels.iter().filter(|r| r.transcribed()).count();
        (reels, with_text)
    }

    pub fn themes(&self) -> Vec<(String, usize)> {
        let mut map: BTreeMap<String, usize> = BTreeMap::new();
        for r in &self.reels {
            *map.entry(r.theme.clone()).or_insert(0) += 1;
        }
        let mut v: Vec<(String, usize)> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    pub fn theme_names(&self) -> Vec<String> {
        self.themes().into_iter().map(|(t, _)| t).collect()
    }

    pub fn transcribed_count(&self) -> usize {
        self.reels.iter().filter(|r| r.transcribed()).count()
    }

    /// Nombre de reels dont le texte est réellement exploitable. Les
    /// transcriptions qui ne contiennent que des sous-titres de plateforme ou
    /// de la musique ne doivent pas gonfler ce chiffre : c'est la mesure honnête
    /// de « ce que j'ai réellement pu lire ».
    pub fn useful_count(&self) -> usize {
        self.reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy())
            .count()
    }

    /// Le contenu « À classer » recouvre deux réalités très différentes, et
    /// les confondre rendait le tableau de bord illisible : la grande majorité
    /// est simplement du texte qui n'existe pas encore.
    pub fn awaiting_text_count(&self) -> usize {
        self.reels
            .iter()
            .filter(|r| !r.transcribed() && r.theme == "À classer")
            .count()
    }

    /// Reels transcrits, exploitables, mais dont le vocabulaire ne permet pas
    /// de trancher : eux seuls méritent le nom d'« à classer ».
    pub fn ambiguous_count(&self) -> usize {
        self.reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy() && r.theme == "À classer")
            .count()
    }

    /// Reels dont la transcription ne dit rien (sous-titres, musique).
    pub fn noise_count(&self) -> usize {
        self.reels.iter().filter(|r| r.noisy()).count()
    }

    /// Reels écartés avec une raison (photo, silence, lien mort). Ce chiffre
    /// manquait : l'écran affichait « 0 en attente » sans dire où étaient
    /// passés 544 réels, ce qui donnait l'impression que rien ne marchait.
    pub fn skipped_count(&self) -> usize {
        self.reels.iter().filter(|r| !r.skip.is_empty()).count()
    }

    /// Efface la raison d'écart pour que ces reels reviennent dans la file.
    ///
    /// Nécessaire parce qu'un écart n'est pas toujours définitif : sur les 277
    /// reels marqués « pas de piste audio », un échantillon de 8 s'est révélé
    /// téléchargeable — la cause était le média du carrousel, pas le reel. Sans
    /// ce retour en arrière, ces reels restaient perdus pour toujours.
    ///
    /// `only_transient` limite la reprise aux écarts qui peuvent se démentir
    /// (lien qui n'a pas répondu), et laisse de côté ceux qui sont certains
    /// (photo sans son).
    pub fn retry_skipped(&mut self, only_transient: bool) -> usize {
        let mut n = 0;
        for r in &mut self.reels {
            if r.skip.is_empty() {
                continue;
            }
            if only_transient && is_permanent_skip(&r.skip) && !transient_skip(&r.skip) {
                continue;
            }
            r.skip.clear();
            n += 1;
        }
        if n > 0 {
            self.save();
        }
        n
    }

    /// Répartition par thématique, en séparant explicitement les reels sans
    /// texte de ceux qui ont été classés. Sans cette séparation, la première
    /// barre du graphique écrasait toutes les autres.
    pub fn themed_breakdown(&self) -> Vec<(String, usize)> {
        let mut map: BTreeMap<String, usize> = BTreeMap::new();
        for r in &self.reels {
            if !r.transcribed() {
                continue;
            }
            if r.noisy() {
                *map.entry("Sans contenu exploitable".to_string()).or_insert(0) += 1;
            } else {
                *map.entry(r.theme.clone()).or_insert(0) += 1;
            }
        }
        let mut v: Vec<(String, usize)> = map.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    pub fn latest(&self, limit: usize) -> Vec<&Reel> {
        let mut v: Vec<&Reel> = self.reels.iter().collect();
        v.sort_by(|a, b| b.epoch().cmp(&a.epoch()).then(b.id.cmp(&a.id)));
        v.into_iter().take(limit).collect()
    }

    pub fn upsert(&mut self, reel: Reel) {
        if let Some(existing) = self.reels.iter_mut().find(|r| r.id == reel.id) {
            *existing = reel;
        } else {
            self.reels.push(reel);
        }
        self.save();
    }

    pub fn delete(&mut self, id: u64) {
        self.reels.retain(|r| r.id != id);
        self.save();
    }

    pub fn delete_demo(&mut self) {
        self.reels.retain(|r| !r.demo);
        self.save();
    }

    pub fn reset_demo(&mut self) {
        self.reels.retain(|r| !r.demo);
        let now = now_epoch();
        let mut id = self.next_id;
        for mut r in seed_reels(now) {
            r.id = id;
            id += 1;
            r.refresh();
            self.reels.push(r);
        }
        self.next_id = id;
        self.save();
    }

    pub fn clear_all(&mut self) {
        self.reels.clear();
        self.last_sync = now_epoch();
        self.log.clear();
        self.save();
    }

    pub fn sync(&mut self) -> usize {
        let _ = fs::create_dir_all(&self.inbox);
        let mut paths: Vec<PathBuf> = fs::read_dir(&self.inbox)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_file())
                    .filter(|p| {
                        if crate::media::is_media(p) {
                            return true;
                        }
                        matches!(
                            p.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()),
                            Some(ref e) if e == "txt" || e == "md"
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        paths.sort();
        let mut imported = 0;
        for path in paths {
            if crate::media::is_media(&path) {
                // Une vidéo déposée dans la boîte est enregistrée telle quelle :
                // la transcription se lance ensuite, sans déplacer le fichier
                // (le moteur doit pouvoir le relire).
                if self.register_media(&path).is_ok() {
                    imported += 1;
                }
                continue;
            }
            if self.import_path(&path, true).is_ok() {
                imported += 1;
            }
        }
        self.last_sync = now_epoch();
        self.log.push(SyncRun {
            epoch: self.last_sync,
            imported,
        });
        if self.log.len() > 20 {
            self.log.remove(0);
        }
        self.save();
        imported
    }

    /// Enregistre un fichier vidéo ou audio comme reel à transcrire.
    ///
    /// Le fichier n'est pas déplacé : le moteur le relira pour la
    /// transcription. Si le même chemin est déjà connu, rien n'est dupliqué.
    pub fn register_media(&mut self, path: &Path) -> Result<u64, String> {
        let abs = path
            .canonicalize()
            .unwrap_or_else(|_| path.to_path_buf())
            .to_string_lossy()
            .to_string();
        if let Some(existing) = self
            .reels
            .iter()
            .find(|r| !r.source.is_empty() && r.source == abs)
        {
            return Ok(existing.id);
        }
        let stem = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("Vidéo sans nom")
            .replace(['_', '-'], " ");
        let date = fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| date_str(d.as_secs() as i64))
            .unwrap_or_else(|| date_str(now_epoch()));
        let id = self.next_id;
        self.next_id += 1;
        self.reels.push(Reel {
            id,
            demo: false,
            title: ellipsis(stem.trim(), 70),
            author: "Fichier local".to_string(),
            url: String::new(),
            theme: "À classer".to_string(),
            date,
            seconds: 0,
            transcript: String::new(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: abs,
            language: String::new(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        });
        self.save();
        Ok(id)
    }

    /// Note qu'un reel n'a pas de parole exploitable, pour ne pas le
    /// retenter à chaque actualisation.
    pub fn mark_skip(&mut self, id: u64, reason: &str) {
        if let Some(r) = self.reels.iter_mut().find(|r| r.id == id) {
            r.skip = reason.to_string();
            self.save();
        }
    }

    /// Installe le résultat du moteur sur un reel : le texte remplace la
    /// transcription vide, la thématique se déduit, le résumé se recalcule.
    pub fn apply_transcription(
        &mut self,
        id: u64,
        text: &str,
        seconds: u32,
        language: &str,
    ) -> Option<Reel> {
        let item = self.reels.iter_mut().find(|r| r.id == id)?;
        item.transcript = text.trim().to_string();
        if seconds > 0 {
            item.seconds = seconds;
        }
        item.language = language.to_string();
        item.refresh();
        let copy = item.clone();
        self.save();
        Some(copy)
    }

    /// Reels importés par lien qui attendent encore leur texte. La file sert
    /// au bouton « récupérer l'audio et transcrire » de l'écran Transcription.
    pub fn pending_urls(&self) -> Vec<u64> {
        let mut v: Vec<(i64, u64)> = self
            .reels
            .iter()
            .filter(|r| r.transcript.trim().is_empty())
            .filter(|r| r.skip.is_empty())
            .filter(|r| is_reel_url(&r.url))
            .map(|r| (r.epoch(), r.id))
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().map(|(_, id)| id).collect()
    }

    pub fn needing_text_count(&self) -> usize {
        self.reels
            .iter()
            .filter(|r| !r.transcribed() && r.skip.is_empty())
            .count()
    }

    /// Reels dont le fichier source n'a pas encore de texte : c'est la file
    /// d'attente du bouton « tout transcrire ».
    pub fn pending_media(&self) -> Vec<u64> {
        let mut v: Vec<(i64, u64)> = self
            .reels
            .iter()
            .filter(|r| !r.source.is_empty() && !r.transcribed() && r.skip.is_empty())
            .filter(|r| Path::new(&r.source).is_file())
            .map(|r| (r.epoch(), r.id))
            .collect();
        v.sort_by(|a, b| b.0.cmp(&a.0));
        v.into_iter().map(|(_, id)| id).collect()
    }

    /// Actualisation complète, utilisable sans fenêtre : elle scanne la boîte
    /// de dépôt, enregistre les vidéos inconnues, transcrit celles qui
    /// attendent, et écrit le compte rendu du jour. C'est cette méthode que
    /// la tâche planifiée appelle une fois par jour.
    pub fn refresh_all(&mut self, engine: &crate::media::Transcriber) -> RefreshReport {
        let mut report = RefreshReport::default();
        report.registered = self.sync();
        if !engine.ready() {
            report.engine_missing = true;
            return report;
        }
        for id in self.pending_media() {
            let path = match self.reels.iter().find(|r| r.id == id) {
                Some(r) if !r.source.is_empty() => r.source.clone(),
                _ => continue,
            };
            match engine.run(Path::new(&path)) {
                Ok(t) => {
                    self.apply_transcription(id, &t.text, t.seconds, &t.language);
                    report.transcribed += 1;
                }
                Err(e) => {
                    report.failed += 1;
                    report.errors.push(format!("{path} : {e}"));
                }
            }
        }
        // Reels venus d'un lien (import Instagram) : on tente l'audio.
        //
        // Deux garde-fous, appris sur la vraie bibliothèque : Instagram refuse
        // les liens anonymes, donc chaque tentative peut coûter 90 s. Sur
        // 1 185 liens, une actualisation ne rendrait jamais la main. On borne
        // donc le nombre d'essais par passage, on s'arrête après plusieurs
        // échecs consécutifs, et on laisse la personne choisir la suite.
        // Budget serré : une tâche quotidienne doit rendre la main en quelques
        // minutes, pas en un quart d'heure. Les reels non traités aujourd'hui
        // le seront demain ; leur texte n'est pas urgent à la seconde.
        const MAX_URL_ATTEMPTS: usize = 4;
        const MAX_CONSECUTIVE_FAILURES: usize = 2;
        const TIME_BUDGET: std::time::Duration = std::time::Duration::from_secs(360);
        let started = std::time::Instant::now();
        let mut attempts = 0usize;
        let mut consecutive_failures = 0usize;
        for id in self.pending_urls() {
            if attempts >= MAX_URL_ATTEMPTS
                || consecutive_failures >= MAX_CONSECUTIVE_FAILURES
                || started.elapsed() > TIME_BUDGET
            {
                report.url_budget_exhausted = true;
                break;
            }
            let url = match self.reels.iter().find(|r| r.id == id) {
                Some(r) => r.url.clone(),
                None => continue,
            };
            attempts += 1;
            match engine.run_url(&url) {
                Ok(t) => {
                    self.apply_transcription(id, &t.text, t.seconds, &t.language);
                    report.transcribed += 1;
                    consecutive_failures = 0;
                }
                Err(e) => {
                    report.failed += 1;
                    report.skipped += 1;
                    consecutive_failures += 1;
                    self.mark_skip(id, &e);
                    report.errors.push(format!("{url} : {e}"));
                }
            }
        }
        if let Ok(path) = self.save_report(Some(1)) {
            report.report = Some(path);
        }
        // Le catalogue d'outils suit la même cadence que le compte rendu : il
        // est recalculé à partir des textes, donc il devient faux dès qu'un
        // reel est transcrit sans être repris.
        if let Ok(path) = self.save_tools_report() {
            report.tools_report = Some(path);
        }
        self.save();
        report
    }

    pub fn import_path(&mut self, path: &Path, archive: bool) -> Result<String, String> {
        let content = fs::read_to_string(path).map_err(|e| e.to_string())?;
        let fallback = path
            .file_stem()
            .and_then(|n| n.to_str())
            .unwrap_or("Note importée")
            .replace(['_', '-'], " ");
        let modified = fs::metadata(path)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| date_str(d.as_secs() as i64))
            .unwrap_or_else(|| date_str(now_epoch()));
        let (mut reel, _) = parse_note(&content, &fallback);
        reel.id = self.next_id;
        self.next_id += 1;
        reel.date = if reel.date.is_empty() { modified } else { reel.date };
        reel.refresh();
        let title = reel.title.clone();
        self.reels.push(reel);
        self.save();
        if archive {
            let dir = self.inbox.join("importes");
            let _ = fs::create_dir_all(&dir);
            let file_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("note.txt");
            let mut dest = dir.join(file_name);
            if dest.exists() {
                let stem = path.file_stem().and_then(|n| n.to_str()).unwrap_or("note");
                dest = dir.join(format!("{}-{}.txt", stem, now_epoch()));
            }
            let _ = fs::rename(path, dest);
        }
        Ok(title)
    }

    /// Ajoute un seul reel à partir de son lien, quand il n'est pas encore
    /// connu. Utilisé par la ligne de commande : `--transcribe <lien>`.
    pub fn import_instagram_export_link(&mut self, url: &str) -> Result<u64, String> {
        if !is_reel_url(url) {
            return Err("Ce lien ne pointe pas vers une publication Instagram.".to_string());
        }
        if let Some(r) = self.reels.iter().find(|r| r.url == url) {
            return Ok(r.id);
        }
        let code = url
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("reel")
            .to_string();
        let id = self.next_id;
        self.next_id += 1;
        self.reels.push(Reel {
            id,
            demo: false,
            title: format!("Reel {code}"),
            author: "Instagram".to_string(),
            url: url.to_string(),
            theme: "À classer".to_string(),
            date: date_str(now_epoch()),
            seconds: 0,
            transcript: String::new(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: String::new(),
            language: String::new(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        });
        self.save();
        Ok(id)
    }

    /// Imports the link list from Instagram's official "saved posts" export.
    /// The export contains links, usernames and save dates, but no caption or audio.
    pub fn import_instagram_export(&mut self, path: &Path) -> Result<usize, String> {
        let text = fs::read_to_string(path).map_err(|e| format!("Fichier illisible : {e}"))?;
        let json: serde_json::Value = serde_json::from_str(&text).map_err(|_| {
            "Ce fichier n'est pas un JSON valide. Choisissez saved_posts.json.".to_string()
        })?;
        let mut found: Vec<(String, String, i64, bool)> = Vec::new();
        if let Some(items) = json.get("saved_saved_media").and_then(|v| v.as_array()) {
            for item in items {
                let author = item
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                collect_saved_links(item, &author, &mut found);
            }
        }
        if found.is_empty() {
            collect_saved_links(&json, "", &mut found);
        }
        if found.is_empty() {
            return Err(
                "Aucun reel enregistré trouvé. Vérifiez que l'export contient bien « Enregistré »."
                    .to_string(),
            );
        }
        let mut imported = 0;
        let mut enriched = 0;
        let mut seen: Vec<String> = Vec::new();
        for (href, author, ts, is_collection) in found {
            // Un réel déjà connu peut gagner une collection : la première
            // collecte passe par « toutes » (sans collection), les suivantes
            // parcourent chaque collection. Ignorer les doublons perdait donc
            // exactement l'information qu'on venait chercher.
            // Retrouver le réel existant par son CODE court, pas par l'URL
            // exacte. Instagram sert la même publication sous /p/, /reel/ et
            // /reels/ : comparer les URL entières faisait croire à un nouveau
            // réel, l'import refusait alors en bloc (« déjà dans votre
            // bibliothèque ») et aucune collection n'était enrichie.
            if let Some(existing) = self.reels.iter_mut().find(|r| reel_code(&r.url) == reel_code(&href)) {
                let already: Vec<String> = existing
                    .collection
                    .split('|')
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect();
                let mut merged = already.clone();
                for name in author.split('|') {
                    let n = name.trim();
                    if !n.is_empty()
                        && !n.eq_ignore_ascii_case("toutes")
                        && !merged.iter().any(|m| m == n)
                    {
                        merged.push(n.to_string());
                    }
                }
                if merged.len() != already.len() {
                    existing.collection = merged.join("|");
                    enriched += 1;
                }
                continue;
            }
            if seen.iter().any(|u| u == &href) {
                continue;
            }
            seen.push(href.clone());
            // Le champ « title » de l'export a deux origines, et les confondre
            // a produit des centaines de « Reel de @toutes » :
            //
            // * l'export officiel de Meta y met le compte propriétaire ;
            // * le pont de collecte y met le nom de la collection parcourue.
            //
            // Un compte est un identifiant court sans espace (« creator_one »).
            // Un nom de collection est un libellé libre (« Mes recettes 2026 »),
            // souvent avec espaces ou majuscules. C'est ce qui les sépare.
            let raw_title = author.trim();
            // Deux origines possibles pour ce champ, et une seule vérité :
            //  * `is_collection` = vrai → le pont a écrit une liste de
            //    collections, le champ en contient les noms séparés par « | » ;
            //  * faux → c'est l'export officiel de Meta, le champ porte le
            //    pseudo du créateur.
            // On ne devine plus rien d'après la forme du texte : « Ai »,
            // « New », « Anime » et « Github » sont des collections valides qui
            // ressemblent à des pseudos.
            let names: Vec<String> = if is_collection {
                raw_title
                    .split('|')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("toutes"))
                    .collect()
            } else {
                Vec::new()
            };
            let collection = names.join("|");
            let display = names.first().cloned().unwrap_or_default();
            let (collection, author_label, title) = if is_collection {
                if names.is_empty() {
                    // Collection « toutes » uniquement : aucun rangement réel.
                    (String::new(), "Instagram".to_string(), "Reel enregistré".to_string())
                } else {
                    (
                        collection,
                        "Instagram".to_string(),
                        format!("Reel enregistré · {display}"),
                    )
                }
            } else if raw_title.is_empty() {
                (String::new(), "Import Instagram".to_string(), "Reel enregistré".to_string())
            } else {
                let h = raw_title.trim_start_matches('@');
                (String::new(), format!("@{h}"), format!("Reel de @{h}"))
            };
            let date = if ts > 0 {
                date_str(ts)
            } else {
                date_str(now_epoch())
            };
            self.reels.push(Reel {
                id: self.next_id,
                demo: false,
                title,
                author: author_label,
                url: href,
                theme: "À classer".to_string(),
                date,
                seconds: 0,
                transcript: String::new(),
                summary: String::new(),
                points: Vec::new(),
                tags: Vec::new(),
                seen: false,
                source: String::new(),
                language: String::new(),
                skip: String::new(),
                collection,
                short_title: String::new(),
                noise: false,
            });
            self.next_id += 1;
            imported += 1;
        }
        if imported == 0 && enriched == 0 {
            // Ce n'est pas un échec : la collecte ne contenait rien de neuf.
            // L'annoncer comme une erreur faisait croire à une panne alors que
            // la bibliothèque était simplement à jour.
            return Err("Rien de neuf : toutes ces publications sont déjà présentes, avec leurs collections.".to_string());
        }
        self.save();
        // Le total rendu compte des deux effets : des réels ajoutés et des
        // réels existants qui ont gagné une collection. Sinon un import
        // d'enrichissement seul affichait « 0 importé » et passait pour un échec.
        Ok(imported + enriched)
    }

    pub fn report_markdown(&self, days: Option<i64>) -> String {
        let now = now_epoch();
        let cutoff = days.map(|d| date_str(now - d * DAY));
        let mut reels: Vec<&Reel> = self
            .reels
            .iter()
            .filter(|r| cutoff.as_ref().map(|c| r.date.as_str() >= c.as_str()).unwrap_or(true))
            .collect();
        reels.sort_by(|a, b| b.epoch().cmp(&a.epoch()));

        // Seuls les reels lisibles et classés entrent dans la synthèse. Le
        // reste est compté à part : un compte rendu qui liste 1 500 fiches
        // sans texte n'est pas un compte rendu.
        let digest: Vec<&Reel> = reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy() && r.theme != "À classer")
            .copied()
            .collect();
        let pending = reels.iter().filter(|r| !r.transcribed()).count();
        let ambiguous = reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy() && r.theme == "À classer")
            .count();
        let noise = reels.iter().filter(|r| r.noisy()).count();

        let mut groups: BTreeMap<String, Vec<&Reel>> = BTreeMap::new();
        for r in &digest {
            groups.entry(r.theme.clone()).or_default().push(r);
        }
        let mut group_list: Vec<(String, Vec<&Reel>)> = groups.into_iter().collect();
        group_list.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));

        let period = match days {
            Some(d) => format!("{} derniers jours", d),
            None => "depuis le début".to_string(),
        };
        let mut out = String::new();
        out.push_str(&format!(
            "# Compte rendu de veille\n\n{} · {}\n\n",
            french_date_long(now),
            period
        ));
        out.push_str(&format!(
            "{} reels sur la période, dont {} avec un texte exploitable, répartis sur {} thématiques.\n\n",
            reels.len(),
            digest.len(),
            group_list.len()
        ));

        out.push_str("## Synthèse\n\n");
        if digest.is_empty() {
            out.push_str(
                "Aucun reel de cette période n'a encore de texte exploitable : il n'y a rien à résumer pour l'instant.\n\n",
            );
        } else {
            for r in digest.iter().take(6) {
                let s = first_sentence(if r.summary.is_empty() {
                    &r.transcript
                } else {
                    &r.summary
                });
                out.push_str(&format!(
                    "- **{}** ({}) : {}\n",
                    r.display_title(),
                    r.theme,
                    s
                ));
            }
            out.push('\n');
        }

        for (theme, list) in &group_list {
            out.push_str(&format!("## {} ({})\n\n", theme, list.len()));
            for r in list.iter() {
                out.push_str(&format!("### {}\n\n", r.display_title()));
                out.push_str(&format!(
                    "{} · {} · {} · {}\n\n",
                    if r.author.is_empty() { "Auteur inconnu" } else { &r.author },
                    french_date_short(r.epoch()),
                    if r.seconds > 0 {
                        format!("{} s", r.seconds)
                    } else {
                        "durée inconnue".to_string()
                    },
                    if r.auto_transcribed() {
                        "transcrit automatiquement"
                    } else if r.transcribed() {
                        "texte fourni"
                    } else {
                        "à transcrire"
                    }
                ));
                if !r.url.is_empty() {
                    out.push_str(&format!("{}\n\n", r.url));
                }
                if r.transcribed() {
                    out.push_str(&format!("{}\n\n", r.summary));
                    if !r.points.is_empty() {
                        out.push_str("Points clés :\n");
                        for p in &r.points {
                            out.push_str(&format!("- {}\n", p));
                        }
                        out.push('\n');
                    }
                    if !r.tags.is_empty() {
                        out.push_str(&format!("Mots-clés : {}\n\n", r.tags.join(", ")));
                    }
                }
            }
        }

        if pending + ambiguous + noise > 0 {
            out.push_str("## Ce qui reste à traiter\n\n");
            if pending > 0 {
                out.push_str(&format!(
                    "- {pending} reel(s) sans transcription : aucun texte à résumer.\n"
                ));
            }
            if ambiguous > 0 {
                out.push_str(&format!(
                    "- {ambiguous} reel(s) au texte lisible mais dont la thématique ne peut pas être tranchée.\n"
                ));
            }
            if noise > 0 {
                out.push_str(&format!(
                    "- {noise} reel(s) dont le texte ne contient aucune information (musique, sous-titres de plateforme).\n"
                ));
            }
            out.push('\n');
        }
        out
    }

    pub fn save_report(&self, days: Option<i64>) -> Result<PathBuf, String> {
        let dir = data_dir().join("rapports");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("rapport-{}.md", date_str(now_epoch())));
        fs::write(&path, self.report_markdown(days)).map_err(|e| e.to_string())?;
        Ok(path)
    }

    fn seed(&mut self) {
        let now = now_epoch();
        self.reels = seed_reels(now);
        self.next_id = self.reels.iter().map(|r| r.id).max().unwrap_or(0) + 1;
        self.last_sync = now - 3 * 3600;
        self.log = vec![
            SyncRun {
                epoch: now - 3 * 3600,
                imported: 2,
            },
            SyncRun {
                epoch: now - DAY - 2 * 3600,
                imported: 1,
            },
        ];
    }

    /// Le catalogue des outils dont parlent les reels transcrits et
    /// exploitables. Les reels sans texte ou réduits à du bruit n'apportent
    /// aucun nom d'outil : les inclure ne ferait que gonfler le calcul.
    pub fn tools_catalogue(&self) -> Vec<crate::tools::ToolEntry> {
        // Empreinte bon marché : elle change dès qu'un réel est ajouté,
        // supprimé ou transcrit, ce qui suffit à invalider le cache.
        let count = self.reels.len() as u64;
        let lens: usize = self
            .reels
            .iter()
            .map(|r| r.transcript.len() + r.skip.len())
            .sum();
        if let Some((c, l, cached)) = self.tools_cache.borrow().as_ref() {
            if *c == count && *l == lens {
                return cached.clone();
            }
        }
        let entries: Vec<(u64, String)> = self
            .reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy())
            .map(|r| (r.id, r.transcript.clone()))
            .collect();
        // Le code du réel est ce qui relie un nom lu à l'image à son reel : sans
        // lui, noms_verifies.json ne peut pas être appliqué.
        let codes: std::collections::BTreeMap<u64, String> = self
            .reels
            .iter()
            .map(|r| (r.id, reel_code(&r.url)))
            .collect();
        let cat = crate::tools::catalogue_avec_verifies(
            &entries,
            &crate::tools::charge_noms_verifies(),
            |id| codes.get(&id).cloned().unwrap_or_default(),
        );
        *self.tools_cache.borrow_mut() = Some((count, lens, cat.clone()));
        cat
    }

    /// Le catalogue en markdown : le livrable qu'on peut lire hors de
    /// l'application, archiver, ou comparer d'une semaine à l'autre.
    ///
    /// Il est groupé par famille d'outils, pas par ordre de popularité : la
    /// question à laquelle il répond n'est pas « quels sont les 10 premiers »
    /// mais « qu'est-ce que j'ai dans chaque rayon ».
    pub fn tools_markdown(&self) -> String {
        let catalogue = self.tools_catalogue();
        let cited: usize = self
            .reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy())
            .count();
        let mut out = String::new();
        out.push_str("# Outils repérés dans la veille\n\n");
        out.push_str(&format!(
            "{} outil(s) distinct(s), relevés dans {} reel(s) transcrit(s) et exploitable(s).\n\n",
            catalogue.len(),
            cited
        ));
        if catalogue.is_empty() {
            out.push_str(
                "Aucun outil reconnu. Le catalogue ne se remplit qu'à partir des \
                 transcriptions : transcrivez d'abord vos reels.\n",
            );
            return out;
        }

        // Regroupement par famille, dans l'ordre déclaré du catalogue pour que
        // deux exécutions donnent exactement la même page.
        for category in crate::tools::CATEGORIES {
            let mut rows: Vec<&crate::tools::ToolEntry> = catalogue
                .iter()
                .filter(|t| t.hit.category == *category)
                .collect();
            if rows.is_empty() {
                continue;
            }
            rows.sort_by(|a, b| {
                b.hit
                    .reels
                    .cmp(&a.hit.reels)
                    .then(a.hit.name.cmp(&b.hit.name))
            });
            let total: usize = rows.iter().map(|t| t.hit.reels).sum();
            out.push_str(&format!(
                "## {} — {} outil(s), {} citation(s)\n\n",
                category,
                rows.len(),
                total
            ));
            for t in rows {
                let stars = match t.hit.stars {
                    Some(s) if s >= 1000 => format!(" · {:.0} k étoiles", s as f32 / 1000.0),
                    Some(s) => format!(" · {s} étoiles"),
                    None => String::new(),
                };
                out.push_str(&format!(
                    "- **{}** — {} reel(s){}\n",
                    t.hit.name, t.hit.reels, stars
                ));
                // La fonction : ce qui distingue un nom d'une étiquette vide.
                // Classé par bloc sans ça, l'utilisateur ne sait toujours pas
                // à quoi sert chaque entrée.
                if let Some(f) = t.hit.fonction {
                    out.push_str(&format!("  - {f}\n"));
                }
                // Verdict visuel : c'est ce qui distingue « entendu dans un
                // reel » de « lu à l'écran et confirmé ». Le lecteur du rapport
                // ne doit pas avoir à refaire la vérification.
                if let (Some(confiance), Some(lien)) = (t.hit.confiance, t.hit.officiel) {
                    out.push_str(&format!(
                        "  - ✔ vérifié à l'image ({confiance}) · `{lien}`\n"
                    ));
                }
                // Les liens réellement cités, bornés : au-delà de trois, la
                // ligne devient illisible et le reel entier reste consultable.
                if !t.links.is_empty() {
                    let shown: Vec<String> =
                        t.links.iter().take(3).map(|l| format!("`{l}`")).collect();
                    out.push_str(&format!("  - liens cités : {}\n", shown.join(", ")));
                }
                for id in t.reel_ids.iter().take(3) {
                    if let Some(r) = self.reels.iter().find(|r| r.id == *id) {
                        out.push_str(&format!(
                            "  - [{}]({}) — {}\n",
                            ellipsis(&r.display_title(), 70),
                            r.url,
                            r.date
                        ));
                    }
                }
            }
            out.push('\n');
        }
        out.push_str(&format!(
            "---\n\nCatalogue bâti sur une liste fermée de {} outils connus : un outil \
             absent de cette liste n'est pas repéré. Les noms propres déformés par la \
             reconnaissance vocale (« base superbe » pour Supabase) sont corrigés avant \
             l'extraction.\n",
            crate::tools::CATALOG_SIZE
        ));
        out
    }

    /// Diagnostic du catalogue : ce qui est lu, ce qui est retenu, et ce que
    /// chaque règle de filtrage écarte.
    ///
    /// Trois causes opposées peuvent vider l'écran Outils : la détection ne
    /// trouve rien, la famille n'est pas affichée, ou le filtre de corroboration
    /// jette tout. Les confondre coûte des heures ; ce texte les sépare.
    pub fn tools_audit(&self) -> String {
        let entries: Vec<(u64, String)> = self
            .reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy())
            .map(|r| (r.id, r.transcript.clone()))
            .collect();
        let brut = crate::tools::extract_all(&entries);
        let cat = self.tools_catalogue();

        let mut par_famille: BTreeMap<String, usize> = BTreeMap::new();
        for t in &cat {
            *par_famille.entry(t.hit.category.clone()).or_insert(0) += 1;
        }

        let mut out = String::new();
        out.push_str(&format!("reels lus (texte non vide, non bruité) : {}\n", entries.len()));
        out.push_str(&format!("mentions brutes avant filtrage        : {}\n", brut.len()));
        out.push_str(&format!("outils retenus dans le catalogue      : {}\n", cat.len()));
        out.push_str(&format!(
            "dont vérifiés à l'image                : {}\n",
            cat.iter().filter(|t| t.hit.confiance.is_some()).count()
        ));
        out.push_str(&format!(
            "écartés par le filtre de corroboration : {}\n",
            brut.len().saturating_sub(cat.len())
        ));
        out.push_str("\nrépartition par famille :\n");
        for (famille, n) in &par_famille {
            out.push_str(&format!("  {:<26} {}\n", famille, n));
        }
        out.push_str("\nmentions découvertes hors catalogue, écartées (top 25) :\n");
        let connus: std::collections::HashSet<String> =
            cat.iter().map(|t| t.hit.name.to_lowercase()).collect();
        let mut hors: Vec<(String, usize)> = brut
            .into_iter()
            .filter(|(n, _)| !connus.contains(&n.to_lowercase()))
            .fold(BTreeMap::new(), |mut m, (n, _)| {
                *m.entry(n).or_insert(0) += 1;
                m
            })
            .into_iter()
            .collect();
        hors.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (nom, n) in hors.iter().take(25) {
            out.push_str(&format!("  {n:3} {nom}\n"));
        }
        out.push_str(&format!("  … {} nom(s) au total\n", hors.len()));
        out
    }

    /// Écrit le catalogue à côté des comptes rendus et renvoie son chemin.
    pub fn save_tools_report(&self) -> Result<PathBuf, String> {
        let dir = data_dir().join("rapports");
        fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let path = dir.join(format!("outils-{}.md", date_str(now_epoch())));
        fs::write(&path, self.tools_markdown()).map_err(|e| e.to_string())?;
        Ok(path)
    }
}

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
        .replace('\r', "")
}

fn unesc(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

fn collect_saved_links(
    value: &serde_json::Value,
    author: &str,
    out: &mut Vec<(String, String, i64, bool)>,
) {
    match value {
        serde_json::Value::Object(map) => {
            if let Some(href) = map.get("href").and_then(|v| v.as_str()) {
                if is_saved_media_url(href) {
                    let ts = map
                        .get("timestamp")
                        .and_then(|v| v.as_i64())
                        .or_else(|| {
                            map.get("timestamp")
                                .and_then(|v| v.as_str())
                                .and_then(|s| s.parse().ok())
                        })
                        .unwrap_or(0);
                    // Le pont écrit une liste `collections` ; l'export officiel
                    // de Meta n'en a pas et met le pseudo du créateur dans
                    // « title ». La PRÉSENCE de la clé tranche, au lieu de
                    // deviner d'après l'orthographe : « Ai », « New », « Anime »
                    // et « Github » sont des collections et ressemblent
                    // exactement à des pseudos. Deviner les vidait toutes.
                    let has_collections = map.get("collections").is_some();
                    if has_collections {
                        let names: Vec<String> = map
                            .get("collections")
                            .and_then(|v| v.as_array())
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str())
                                    .map(|s| s.trim().to_string())
                                    .filter(|s| {
                                        !s.is_empty() && !s.eq_ignore_ascii_case("toutes")
                                    })
                                    .collect()
                            })
                            .unwrap_or_default();
                        out.push((href.to_string(), names.join("|"), ts, true));
                    } else {
                        out.push((href.to_string(), author.to_string(), ts, false));
                    }
                }
            }
            for child in map.values() {
                collect_saved_links(child, author, out);
            }
        }
        serde_json::Value::Array(items) => {
            for child in items {
                collect_saved_links(child, author, out);
            }
        }
        _ => {}
    }
}

/// Vrai quand l'échec ne se démentira pas : photo, carrousel muet, musique
/// seule, compte privé. Un simple délai réseau n'en fait pas partie.
pub fn is_permanent_skip(reason: &str) -> bool {
    let r = reason.to_lowercase();
    r.contains("pas de parole")
        || r.contains("pas de piste audio")
        || r.contains("privé")
        || r.contains("abonnés")
        || r.contains("convertie en audio")
}

/// Vrai quand l'écart vient d'un empêchement temporaire — réseau, session
/// expirée, publication protégée — et mérite une nouvelle tentative.
///
/// La distinction compte : un « pas de piste audio » est définitif (la photo
/// n'aura jamais de son), mais un « Instagram n'a pas répondu » ne l'est pas.
/// Sans elle, on soit retentait 544 fois pour rien, soit abandonnait
/// définitivement des reels récupérables.
pub fn transient_skip(reason: &str) -> bool {
    let r = reason.to_lowercase();
    r.contains("n'a pas répondu")
        || r.contains("audio indisponible")
        || r.contains("session")
        || r.contains("timeout")
        || r.contains("réseau")
}

/// Un lien Instagram qui pointe vers une publication réelle. Le lien de site
/// seul (« https://www.instagram.com/ ») n'est pas un média.
/// Le code court d'une publication Instagram (« DgKVwBtO9AY »).
///
/// C'est la seule partie stable de l'URL : Instagram sert le même contenu sous
/// `/p/`, `/reel/` et `/reels/`, et le pont de collecte choisit la forme selon
/// la page d'où il vient. Comparer les URL entières fait donc passer un réel
/// connu pour un nouveau.
pub fn reel_code(url: &str) -> String {
    let trimmed = url.trim_end_matches('/');
    match trimmed.rsplit('/').next() {
        Some(seg) if !seg.is_empty() && seg != "p" && seg != "reel" && seg != "reels" => {
            seg.to_string()
        }
        _ => String::new(),
    }
}

pub fn is_reel_url(url: &str) -> bool {
    let Some(pos) = url.find("instagram.com/") else {
        return false;
    };
    let rest = &url[pos + "instagram.com/".len()..];
    let mut parts = rest.split('/');
    match (parts.next(), parts.next()) {
        (Some(kind), Some(code)) => {
            matches!(kind, "reel" | "reels" | "p" | "tv")
                && code.chars().count() >= 5
                && code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        }
        _ => false,
    }
}

fn is_saved_media_url(url: &str) -> bool {
    url.contains("instagram.com")
        && (url.contains("/reel/")
            || url.contains("/reels/")
            || url.contains("/p/")
            || url.contains("/tv/"))
}

fn parse_note(content: &str, fallback_title: &str) -> (Reel, bool) {
    let mut title = String::new();
    let mut author = String::new();
    let mut theme = String::new();
    let mut url = String::new();
    let mut date = String::new();
    let mut seconds = 0u32;
    let mut transcript = String::new();
    let mut header_seen = false;
    let mut body_started = false;
    let mut body_lines: Vec<String> = Vec::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if !body_started {
            if trimmed == "---" {
                body_started = true;
                header_seen = true;
                continue;
            }
            if let Some((key, value)) = trimmed.split_once(':') {
                let k = key.trim().to_lowercase();
                let v = value.trim().to_string();
                let known = matches!(
                    k.as_str(),
                    "titre" | "title" | "auteur" | "author" | "theme" | "thème" | "lien" | "url"
                        | "date" | "duree" | "durée" | "transcription" | "texte" | "caption"
                        | "contenu"
                );
                if known {
                    header_seen = true;
                    match k.as_str() {
                        "titre" | "title" => title = v,
                        "auteur" | "author" => author = v,
                        "theme" | "thème" => theme = v,
                        "lien" | "url" => url = v,
                        "date" => date = date_from_iso(&v).map(date_str).unwrap_or(v),
                        "duree" | "durée" => {
                            seconds = v
                                .chars()
                                .filter(|c| c.is_ascii_digit())
                                .collect::<String>()
                                .parse()
                                .unwrap_or(0)
                        }
                        _ => {
                            transcript.push_str(&v);
                            transcript.push('\n');
                            body_started = true;
                        }
                    }
                    continue;
                }
            }
        }
        body_started = true;
        body_lines.push(line.to_string());
    }
    if !header_seen {
        transcript = content.to_string();
    } else if !body_lines.is_empty() {
        if !transcript.is_empty() {
            transcript.push('\n');
        }
        transcript.push_str(&body_lines.join("\n"));
    }
    if title.trim().is_empty() {
        title = fallback_title.to_string();
    }
    if theme.trim().is_empty() {
        theme = "Non classé".to_string();
    }
    if author.trim().is_empty() {
        author = "Import".to_string();
    }
    (
        Reel {
            id: 0,
            demo: false,
            title: title.trim().to_string(),
            author,
            url,
            theme,
            date,
            seconds,
            transcript: transcript.trim().to_string(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: String::new(),
            language: String::new(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        },
        header_seen,
    )
}

fn seed_reels(now: i64) -> Vec<Reel> {
    let d = |days: i64| date_str(now - days * DAY);
    let raw = vec![
        (
            "Trois réglages simples pour un sommeil plus profond",
            "@sommeil.simple",
            "Sommeil",
            0,
            52,
            "Beaucoup de gens cherchent des solutions compliquées alors que le sommeil se joue sur trois réglages très simples. Le premier réglage concerne la lumière : éteignez les grands écrans une heure avant le coucher et baissez les lumières de la pièce. Le deuxième réglage est la température : une chambre autour de dix-huit degrés favorise l'endormissement. Le troisième réglage est la régularité : se coucher et se lever à la même heure, même le week-end, stabilise l'horloge interne. La caféine reste active jusqu'à huit heures après la dernière tasse, donc évitez le café après quatorze heures. Essayez ces trois ajustements pendant une semaine et notez votre énergie au réveil. La régularité est souvent le levier le plus puissant, avant les compléments et les applications.",
        ),
        (
            "L'assiette qui tient jusqu'au soir",
            "@nutrition.claire",
            "Nutrition",
            1,
            61,
            "La faim de dix-sept heures vient souvent d'un petit-déjeuner trop pauvre en protéines. Une assiette stable contient une source de protéines, des fibres et un peu de bon gras. Les protéines ralentissent la digestion et réduisent les fringales ; pensez aux œufs, aux légumineuses ou au yaourt nature. Les fibres des légumes et des céréales complètes nourrissent aussi le microbiote. Le gras, quand il vient de l'huile d'olive ou des noix, augmente la satiété sans alourdir. Évitez de compenser avec un en-cas sucré à seize heures : ajoutez plutôt une poignée d'amandes. Le repas idéal n'est pas parfait, il est régulier et rassasiant.",
        ),
        (
            "La méthode 3-2-1 pour vider sa tête le soir",
            "@focus.quotidien",
            "Productivité",
            2,
            44,
            "Le soir, le cerveau tourne encore parce qu'il garde la liste de tout ce qui reste à faire. La méthode 3-2-1 propose de vider cette liste en trois passages. D'abord, notez trois choses terminées dans la journée, même petites. Ensuite, choisissez deux priorités pour le lendemain et écrivez-les sur un papier visible. Enfin, notez une seule chose que vous voulez lâcher, une inquiétude ou une tâche inutile. L'exercice prend cinq minutes et réduit la charge mentale avant le coucher. Il ne remplace pas une organisation complète, mais il aide à fermer la journée. La clé est de choisir peu de choses et de les rendre concrètes.",
        ),
        (
            "Filmer une vidéo avec un seul téléphone",
            "@atelier.reel",
            "Création",
            3,
            72,
            "Un bon reel ne dépend pas du matériel mais de la lumière et du cadre. Placez-vous face à une fenêtre, jamais dos à elle, et éteignez les plafonniers qui créent des ombres dures. Stabilisez le téléphone avec les deux mains ou un support simple, puis cadrez le visage au tiers supérieur de l'image. Les trois premières secondes doivent montrer le résultat ou poser une question précise. Parlez un peu plus lentement que dans la conversation et coupez les hésitations au montage. Un plan fixe de dix secondes suffit pour commencer. Filmez trois prises maximum, puis choisissez la plus naturelle : la perfection n'est pas le sujet.",
        ),
        (
            "Ce que personne ne dit sur le premier client",
            "@business.en.clair",
            "Business",
            5,
            68,
            "Trouver son premier client prend plus de temps que prévu, et ce n'est pas un signe d'échec. La plupart des débutants attendent d'avoir un site parfait avant de parler à quelqu'un. Or le premier client vient presque toujours d'une conversation directe, pas d'une publicité. Proposez un résultat précis à une personne que vous connaissez déjà et demandez un retour honnête. Fixez un prix même modeste : gratuit ne valide pas la valeur de votre travail. Demandez ensuite un témoignage et une recommandation, c'est votre meilleur actif. Le premier contrat sert à apprendre, pas à devenir rentable tout de suite.",
        ),
        (
            "Le café : allié ou piège ?",
            "@nutrition.claire",
            "Nutrition",
            6,
            39,
            "Le café n'est ni bon ni mauvais en soi, tout dépend du moment et de la dose. Jusqu'à trois tasses par jour, il peut améliorer la vigilance et la concentration. En revanche, la caféine consommée après quatorze heures perturbe le sommeil de nombreuses personnes. Ajouter beaucoup de sucre transforme la boisson en dessert liquide. Si vous êtes sensible à l'anxiété, réduisez la dose et évitez le café à jeun. Le mieux est d'observer votre sommeil et votre énergie pendant une semaine avant de changer vos habitudes.",
        ),
        (
            "Une semaine de contenu en deux heures",
            "@atelier.reel",
            "Création",
            8,
            57,
            "Produire tous les jours ne demande pas de travailler tous les jours. Choisissez un créneau fixe de deux heures pour tourner plusieurs vidéos d'affilée. Préparez cinq idées à l'avance dans une note, avec une phrase d'accroche pour chacune. Enregistrez les cinq vidéos dans le même décor et la même tenue, puis gardez une heure pour le montage et les légendes. Programmez les publications pour la semaine et gardez une soirée libre pour répondre aux commentaires. Cette méthode réduit la pression quotidienne et améliore la cohérence. La régularité compte plus que la quantité.",
        ),
        (
            "Marcher dix minutes après le repas : vraiment utile ?",
            "@mouvement.simple",
            "Santé",
            9,
            41,
            "",
        ),
    ];
    raw.into_iter()
        .enumerate()
        .map(|(i, (title, author, theme, days, secs, transcript))| {
            let mut r = Reel {
                id: i as u64 + 1,
                demo: true,
                title: title.to_string(),
                author: author.to_string(),
                url: "https://www.instagram.com/".to_string(),
                theme: theme.to_string(),
                date: d(days),
                seconds: secs,
                transcript: transcript.to_string(),
                summary: String::new(),
                points: Vec::new(),
                tags: Vec::new(),
                seen: false,
                source: String::new(),
                language: String::new(),
                skip: String::new(),
                collection: String::new(),
                short_title: String::new(),
                noise: false,
            };
            r.refresh();
            r
        })
        .collect()
}

    #[test]
    fn classifies_themes_by_vocabulary() {
        let sleep = "Le premier réglage concerne la lumière : éteignez les écrans avant le coucher pour mieux dormir la nuit.";
        assert_eq!(classify_theme(sleep).as_deref(), Some("Sommeil"));
        let food = "Une assiette avec des protéines et des légumes tient jusqu'au soir, le repas reste rassasiant.";
        assert_eq!(classify_theme(food).as_deref(), Some("Nutrition"));
        assert_eq!(classify_theme("rien de reconnaissable ici"), None);
        assert_eq!(classify_theme(""), None);
    }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_is_only_auto_filled_when_unset() {
        let mut r = Reel {
            id: 1,
            demo: false,
            title: "t".into(),
            author: "a".into(),
            url: String::new(),
            theme: "À classer".into(),
            date: "2026-11-20".into(),
            seconds: 0,
            transcript: "Le sommeil se joue sur la lumière et le coucher.".into(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: String::new(),
            language: "fr".into(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        };
        r.refresh();
        assert_eq!(r.theme, "Sommeil");
        // Une thématique choisie par la personne n'est jamais écrasée.
        r.theme = "Mes idées".into();
        r.refresh();
        assert_eq!(r.theme, "Mes idées");
    }


    #[test]
    fn long_unpunctuated_transcript_is_split_for_condensing() {
        let t = "trois réglages simples pour un sommeil plus profond, le premier réglage concerne la lumière bleu des écrans, le deuxième est la température de la chambre, autour de 18 degrés, le troisième consiste à écrire ses pensées avant de se coucher pour arrêter de ressacer";
        let sents = sentences(t);
        assert!(sents.len() >= 2, "attendu plusieurs phrases, obtenu {sents:?}");
        assert!(sents.iter().all(|x| x.chars().count() < 200));
        // Sur un texte long, le résumé reste plus court que la transcription.
        let long = format!("{t}, et pour finir un dernier point important sur la régularité du coucher");
        let s = summarize(&long, 2);
        assert!(s.chars().count() < long.chars().count());
    }


    #[test]
    fn roundtrip_dates() {
        let t = date_from_iso("2026-11-21").unwrap();
        assert_eq!(date_str(t), "2026-11-21");
        assert_eq!(civil_from_days(0), (1970, 1, 1));
    }

    #[test]
    fn summary_stays_short_and_informative() {
        let text = "Le sommeil dépend de la lumière. Une chambre fraîche aide à s'endormir. La régularité stabilise l'horloge interne. Le café tardif perturbe la nuit.";
        let s = summarize(text, 2);
        assert!(!s.is_empty());
        assert!(sentences(&s).len() <= 2);
    }

    #[test]
    fn note_headers_are_read() {
        let note = "Titre: Test\nAuteur: @moi\nTheme: Science\nDuree: 42\n---\nUne phrase de transcription assez longue pour compter.";
        let (r, _) = parse_note(note, "fallback");
        assert_eq!(r.title, "Test");
        assert_eq!(r.theme, "Science");
        assert_eq!(r.seconds, 42);
        assert!(r.transcript.contains("Une phrase"));
    }

    #[test]
    fn escaping_roundtrips() {
        let s = "a\tb\nc\\d";
        assert_eq!(unesc(&esc(s)), s);
    }

    #[test]
    fn retry_only_brings_back_transient_failures() {
        // Un écart définitif (photo sans son) ne doit pas revenir dans la file :
        // le retenter consomme du réseau pour rien à chaque actualisation.
        let mut store = Store {
            reels: vec![
                mk_reel(1, "Pas de piste audio (photo, carrousel ou silence)."),
                mk_reel(2, "Instagram n'a pas répondu (session requise)."),
                mk_reel(3, ""),
            ],
            last_sync: now_epoch(),
            next_id: 4,
            tools_cache: std::cell::RefCell::new(None),
            log: Vec::new(),
            data_path: std::env::temp_dir().join(format!("reelscope-retry-{}.tsv", now_epoch())),
            inbox: std::env::temp_dir(),
        };
        let n = store.retry_skipped(true);
        assert_eq!(n, 1, "un seul écart est temporaire");
        assert_eq!(store.reels[0].skip, "Pas de piste audio (photo, carrousel ou silence).");
        assert_eq!(store.reels[1].skip, "");
        assert_eq!(store.reels[2].skip, "");
    }

    fn mk_reel(id: u64, skip: &str) -> Reel {
        Reel {
            id,
            demo: false,
            title: format!("Reel {id}"),
            author: "@test".to_string(),
            url: format!("https://www.instagram.com/p/TEST{id}AAA/"),
            theme: "À classer".to_string(),
            date: "2026-11-25".to_string(),
            seconds: 30,
            transcript: String::new(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: String::new(),
            language: String::new(),
            skip: skip.to_string(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        }
    }

    #[test]
    fn inbox_sync_imports_and_archives_a_note() {
        let dir = std::env::temp_dir().join(format!("reelscope-test-{}", now_epoch()));
        let inbox = dir.join("inbox");
        fs::create_dir_all(&inbox).unwrap();
        fs::write(
            inbox.join("note.txt"),
            "Titre: Test sync\nAuteur: @moi\nTheme: Science\n---\nUne transcription avec assez de mots pour etre condensee correctement. La deuxieme phrase parle de science et de methode. La troisieme phrase ajoute un exemple concret.",
        )
        .unwrap();
        let mut store = Store {
            reels: Vec::new(),
            last_sync: 0,
            next_id: 1,
            tools_cache: std::cell::RefCell::new(None),
            log: Vec::new(),
            data_path: dir.join("data.tsv"),
            inbox: inbox.clone(),
        };
        let n = store.sync();
        assert_eq!(n, 1);
        assert_eq!(store.reels.len(), 1);
        assert!(store.reels[0].transcribed());
        assert!(!store.reels[0].summary.is_empty());
        assert!(!inbox.join("note.txt").exists());
        assert!(inbox.join("importes/note.txt").exists());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn instagram_export_imports_saved_reels_once() {
        let dir = std::env::temp_dir().join(format!("reelscope-ig-{}", now_epoch()));
        fs::create_dir_all(&dir).unwrap();
        let export = dir.join("saved_posts.json");
        fs::write(
            &export,
            r#"{
              "saved_saved_media": [
                {"title": "creator_one", "string_map_data": {"Saved on": {"href": "https://www.instagram.com/reel/AAA111/", "timestamp": 1726000000}}},
                {"title": "creator_two", "string_map_data": {"Saved on": {"href": "https://www.instagram.com/p/BBB222/", "timestamp": 1726000100}}},
                {"title": "creator_two", "string_map_data": {"Saved on": {"href": "https://www.instagram.com/reel/AAA111/", "timestamp": 1726000200}}}
              ]
            }"#,
        )
        .unwrap();
        let mut store = Store {
            reels: Vec::new(),
            last_sync: 0,
            next_id: 1,
            tools_cache: std::cell::RefCell::new(None),
            log: Vec::new(),
            data_path: dir.join("data.tsv"),
            inbox: dir.join("inbox"),
        };
        let n = store.import_instagram_export(&export).unwrap();
        // 2 réels ajoutés + 1 doublon enrichi (même URL vue deux fois dans
        // l'export) : le total rend compte des deux effets, c'est ce qui permet
        // à un import d'enrichissement seul de ne pas passer pour un échec.
        assert_eq!(n, 3);
        assert_eq!(store.reels.len(), 2);
        assert_eq!(store.reels[0].author, "@creator_one");
        assert_eq!(store.reels[0].date, date_str(1726000000));
        assert_eq!(store.reels[0].theme, "À classer");
        assert!(store.reels[0].transcript.is_empty());
        // Un second import ne crée aucun doublon. Il rend maintenant un compte
        // d'enrichissements plutôt qu'une erreur : l'export contient la même
        // URL deux fois, donc il y a bien un doublon à fusionner.
        let again = store.import_instagram_export(&export);
        assert!(again.is_ok(), "un réimport doit enrichir, pas échouer");
        assert_eq!(store.reels.len(), 2, "aucun doublon créé");
        let _ = fs::remove_dir_all(dir);
    }
}

#[cfg(test)]
mod sauvegarde_non_destructive {
    use super::*;

    fn reeling(id: u64) -> Reel {
        Reel {
            id,
            demo: false,
            title: format!("Reel {id}"),
            author: "@test".to_string(),
            url: format!("https://www.instagram.com/p/TEST{id}AAA/"),
            theme: "Tech".to_string(),
            date: "2026-11-25".to_string(),
            seconds: 30,
            transcript: String::new(),
            summary: String::new(),
            points: Vec::new(),
            tags: Vec::new(),
            seen: false,
            source: String::new(),
            language: String::new(),
            skip: String::new(),
            collection: String::new(),
            short_title: String::new(),
            noise: false,
        }
    }

    fn store_at(path: &std::path::Path) -> Store {
        Store {
            reels: Vec::new(),
            last_sync: 0,
            next_id: 1,
            tools_cache: std::cell::RefCell::new(None),
            log: Vec::new(),
            data_path: path.to_path_buf(),
            inbox: std::env::temp_dir(),
        }
    }

    #[test]
    fn un_processus_long_n_efface_pas_un_import_concurrent() {
        let dir = std::env::temp_dir().join(format!("save-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("r.tsv");

        // Processus A connaît deux reels et sauvegarde.
        let mut a = store_at(&path);
        a.reels = vec![reeling(1), reeling(2)];
        a.save();

        // Un import concurrent ajoute un troisième reel sur le disque.
        let mut b = store_at(&path);
        b.parse(&std::fs::read_to_string(&path).unwrap());
        b.reels.push(reeling(3));
        b.save();

        // A termine son travail et réécrit sa copie mémoire, qui ignore le 3.
        a.save();

        let mut final_store = store_at(&path);
        final_store.parse(&std::fs::read_to_string(&path).unwrap());
        let ids: Vec<u64> = final_store.reels.iter().map(|r| r.id).collect();
        assert!(ids.contains(&3), "reel importé en cours de route perdu : {ids:?}");
        assert_eq!(ids.len(), 3, "{ids:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
