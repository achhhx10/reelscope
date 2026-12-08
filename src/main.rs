#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod desktop;
mod media;
mod model;
mod tools;
mod ui;

use app::App;
use eframe::egui;
use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let mut screenshot: Option<PathBuf> = None;
    let mut start_page: Option<app::Page> = None;
    let mut verifies_only = false;
    let mut famille: Option<String> = None;
    let mut import: Option<PathBuf> = None;
    let mut install_desktop = false;
    let mut schedule_daily = false;
    let mut schedule_at: Option<(u32, u32)> = None;
    let mut refresh = false;
    let mut write_report = false;
    let mut pending_mode = false;
    let mut limit = 20usize;
    let mut tools_report = false;
    let mut audit_tools = false;
    let mut transcribe_files: Vec<PathBuf> = Vec::new();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        if args[i] == "--screenshot" {
            if let Some(path) = args.get(i + 1) {
                screenshot = Some(PathBuf::from(path));
                i += 1;
            }
        } else if args[i] == "--import" {
            // Import sans interface : rend ReelScope branchable depuis un
            // script (capture Brave, cron quotidien). Sans ce mode, la seule
            // façon d'importer était le bouton de l'UI — donc aucune
            // automatisation possible.
            if let Some(path) = args.get(i + 1) {
                import = Some(PathBuf::from(path));
                i += 1;
            }
        } else if args[i] == "--transcribe-pending" {
            // Traite la file d'attente réelle : tous les reels importés qui
            // n'ont pas encore de texte. `--limit N` borne la passe.
            pending_mode = true;
        } else if args[i] == "--limit" {
            if let Some(n) = args.get(i + 1).and_then(|v| v.parse::<usize>().ok()) {
                limit = n;
                i += 1;
            }
        } else if args[i] == "--report" {
            // Écrit le compte rendu du jour sans ouvrir la fenêtre : c'est ce
            // qu'une tâche planifiée appelle pour produire le digest quotidien.
            write_report = true;
        } else if args[i] == "--refresh" {
            // Actualisation complète sans fenêtre : boîte de dépôt, puis
            // transcription de ce qui attend, puis compte rendu du jour.
            refresh = true;
        } else if args[i] == "--install-desktop" {
            install_desktop = true;
        } else if args[i] == "--schedule-daily" {
            // Active l'actualisation quotidienne sans réinstaller l'icône.
            schedule_daily = true;
            if let Some(h) = args.get(i + 1).and_then(|v| v.parse::<u32>().ok()) {
                let m = args
                    .get(i + 2)
                    .and_then(|v| v.parse::<u32>().ok())
                    .unwrap_or(0);
                schedule_at = Some((h.min(23), m.min(59)));
                i += 2;
            }
        } else if args[i] == "--transcribe" {
            // Usage en ligne de commande : transcrire sans ouvrir la fenêtre.
            // C'est ce qui rend possible une actualisation planifiée.
            if let Some(path) = args.get(i + 1) {
                transcribe_files.push(PathBuf::from(path));
                i += 1;
            }
        } else if args[i] == "--tools-report" {
            // Catalogue des outils, écrit en markdown : c'est le livrable
            // demandé — rassembler et classer les outils dont parlent les reels.
            tools_report = true;
        } else if args[i] == "--audit-tools" {
            // Diagnostic : combien de reels lus, combien d'outils retenus,
            // combien jetés par chaque règle de filtrage. Existe parce qu'un
            // catalogue « vide » peut venir de trois causes opposées
            // (détection, catégorie d'affichage, filtrage de corroboration) et
            // qu'on ne veut pas les deviner.
            audit_tools = true;
        } else if args[i] == "--verifies" {
            // Écran Outils en mode « vérifiés » : sert à contrôler le rendu
            // sans cliquer, et à montrer d'un coup ce qui a été attesté.
            start_page = Some(app::Page::Tools);
            verifies_only = true;
        } else if args[i] == "--famille" {
            // Ouvre l'écran Outils filtré sur une famille : permet de capturer
            // la preuve d'une section qui vit sous la ligne de flottaison.
            if let Some(f) = args.get(i + 1) {
                start_page = Some(app::Page::Tools);
                famille = Some(f.clone());
                i += 1;
            }
        } else if args[i] == "--page" {
            if let Some(page) = args.get(i + 1) {
                start_page = match page.as_str() {
                    "reels" => Some(app::Page::Reels),
                    "collections" => Some(app::Page::Collections),
                    "transcribe" => Some(app::Page::Transcribe),
                    "tools" => Some(app::Page::Tools),
                    "report" => Some(app::Page::Report),
                    "settings" => Some(app::Page::Settings),
                    _ => Some(app::Page::Dashboard),
                };
                i += 1;
            }
        }
        i += 1;
    }

    let shot_mode = screenshot.is_some();

    // Mode import : on charge le store, on avale le fichier, on rend la main.
    // Aucune fenêtre n'est ouverte — c'est ce qui rend l'outil automatisable.
    if let Some(path) = import {
        let mut store = model::Store::load();
        match store.import_instagram_export(&path) {
            Ok(n) => {
                println!("✓ {n} réel(s) importé(s) dans {}", model::data_dir().display());
                return Ok(());
            }
            Err(err) => {
                eprintln!("✗ import impossible : {err}");
                std::process::exit(1);
            }
        }
    }

    if refresh {
        let engine = media::Transcriber::detect();
        let mut store = model::Store::load();
        let report = store.refresh_all(&engine);
        println!("{}", report.summary());
        if let Some(path) = &report.report {
            println!("Compte rendu du jour : {}", path.display());
        }
        if let Some(path) = &report.tools_report {
            println!("Catalogue d'outils : {}", path.display());
        }
        for e in &report.errors {
            eprintln!("✗ {e}");
        }
        return Ok(());
    }

    if install_desktop {
        match desktop::install_desktop_app() {
            Ok(path) => {
                println!("✓ Application installée : {}", path.display());
                println!("  Double-cliquez sur l'icône ReelScope de votre Bureau.");
                // La personne a demandé une actualisation au moins quotidienne :
                // installer l'icône sans la tâche planifiée laissait cette
                // promesse à sa charge. On l'installe ici, sauf si elle existe
                // déjà avec le bon horaire.
                match desktop::install_daily_schedule(8, 30) {
                    Ok(plist) => println!(
                        "✓ Actualisation quotidienne activée à 8 h 30 ({})",
                        plist.display()
                    ),
                    Err(err) => println!(
                        "⚠ L'application est installée, mais la tâche quotidienne \
                         n'a pas pu l'être : {err}. Elle reste activable depuis les Réglages."
                    ),
                }
                return Ok(());
            }
            Err(err) => {
                eprintln!("✗ installation impossible : {err}");
                std::process::exit(1);
            }
        }
    }

    if schedule_daily {
        let (h, m) = schedule_at.unwrap_or((8, 30));
        match desktop::install_daily_schedule(h, m) {
            Ok(plist) => {
                println!(
                    "✓ Actualisation quotidienne activée à {h:02} h {m:02} : {}",
                    plist.display()
                );
                return Ok(());
            }
            Err(err) => {
                eprintln!("✗ tâche quotidienne impossible : {err}");
                std::process::exit(1);
            }
        }
    }

    // Diagnostic du catalogue : ce qui est lu, ce qui est retenu, ce qui tombe.
    if audit_tools {
        let store = model::Store::load();
        println!("{}", store.tools_audit());
        return Ok(());
    }

    // Catalogue des outils : le livrable « rassembler et classer les outils ».
    // Écrit en markdown à côté des comptes rendus, et affiché en texte.
    if tools_report {
        let store = model::Store::load();
        match store.save_tools_report() {
            Ok(path) => {
                println!("{}", store.tools_markdown());
                println!("Catalogue écrit : {}", path.display());
                return Ok(());
            }
            Err(err) => {
                eprintln!("✗ catalogue impossible : {err}");
                std::process::exit(1);
            }
        }
    }

    // Compte rendu seul : le digest du jour, écrit sur disque et affiché en
    // texte. Aucune fenêtre, aucune transcription — c'est le livrable qu'une
    // tâche planifiée produit une fois par jour.
    if write_report {
        let store = model::Store::load();
        match store.save_report(Some(1)) {
            Ok(path) => {
                println!("{}", store.report_markdown(Some(1)));
                println!("Compte rendu écrit : {}", path.display());
                return Ok(());
            }
            Err(err) => {
                eprintln!("✗ compte rendu impossible : {err}");
                std::process::exit(1);
            }
        }
    }

    // File d'attente : les reels déjà dans la bibliothèque, sans texte.
    if pending_mode {
        let engine = media::Transcriber::detect();
        if !engine.ready() {
            eprintln!("✗ moteur de transcription introuvable");
            std::process::exit(1);
        }
        let mut store = model::Store::load();
        let mut queue = store.pending_media();
        queue.extend(store.pending_urls());
        if queue.is_empty() {
            println!("Rien à transcrire : tous les reels ont déjà leur texte.");
            return Ok(());
        }
        println!(
            "{} reel(s) en attente, {} traité(s) dans cette passe.",
            queue.len(),
            queue.len().min(limit)
        );
        let mut ok = 0;
        let mut ko = 0;
        let mut streak = 0usize;
        for id in queue.into_iter().take(limit) {
            // Instagram refuse la plupart des liens anonymes : après trois
            // échecs d'affilée, la passe s'arrête au lieu de faire attendre
            // la personne pour rien. Les reels restent dans la liste.
            if streak >= 3 {
                println!("Arrêt après 3 échecs consécutifs : Instagram demande une session.");
                break;
            }
            let item = match store.reels.iter().find(|r| r.id == id) {
                Some(r) => r.clone(),
                None => continue,
            };
            println!("→ [{}] {}", item.id, if item.url.is_empty() { &item.source } else { &item.url });
            let result = if !item.source.is_empty() {
                engine.run(std::path::Path::new(&item.source))
            } else {
                engine.run_url(&item.url)
            };
            match result {
                Ok(t) => {
                    store.apply_transcription(id, &t.text, t.seconds, &t.language);
                    ok += 1;
                    streak = 0;
                    println!("   ✓ {} mots", t.text.split_whitespace().count());
                }
                Err(e) => {
                    ko += 1;
                    // Un reel sans parole ne doit pas revenir à chaque passe.
                    if model::is_permanent_skip(&e) {
                        store.mark_skip(id, &e);
                    }
                    streak += 1;
                    println!("   ✗ {e}");
                }
            }
        }
        println!("{ok} transcrit(s) · {ko} sans texte");
        return Ok(());
    }

    // Mode ligne de commande : transcrire des fichiers et rendre la main.
    if !transcribe_files.is_empty() {
        let engine = media::Transcriber::detect();
        if !engine.ready() {
            eprintln!("✗ moteur de transcription introuvable");
            std::process::exit(1);
        }
        let mut store = model::Store::load();
        let mut failures = 0;
        for path in &transcribe_files {
            let text = path.to_string_lossy().to_string();
            // Un argument qui commence par http est un lien de reel : on
            // récupère son audio avant de transcrire. Sinon c'est un fichier.
            let is_link = text.starts_with("http");
            println!("… {text}");
            let existing = if is_link {
                store
                    .reels
                    .iter()
                    .find(|r| r.url == text)
                    .map(|r| r.id)
                    .or_else(|| {
                        // Lien inconnu : on l'ajoute comme un reel à suivre.
                        store.import_instagram_export_link(&text).ok()
                    })
            } else {
                store.register_media(path).ok()
            };
            let Some(id) = existing else {
                eprintln!("✗ {text} : reel introuvable");
                failures += 1;
                continue;
            };
            let result = if is_link {
                engine.run_url(&text)
            } else {
                engine.run(path)
            };
            match result {
                Ok(t) => {
                    store.apply_transcription(id, &t.text, t.seconds, &t.language);
                    println!("✓ {} mots transcrits", t.text.split_whitespace().count());
                }
                Err(err) => {
                    eprintln!("✗ {text} : {err}");
                    failures += 1;
                }
            }
        }
        if failures > 0 {
            std::process::exit(1);
        }
        return Ok(());
    }

    let options = native_options(shot_mode);
    eframe::run_native(
        "ReelScope",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            ui::install_style(&cc.egui_ctx);
            let mut app = App::new(screenshot);
            if let Some(page) = start_page {
                app.page = page;
            }
            app.tool_verifies_only = verifies_only;
            if let Some(f) = famille.clone() {
                app.tool_filter = Some(f.clone());
                // Une famille filtrée s'ouvre dépliée : sinon la capture (et
                // l'utilisateur) ne voit que cinq lignes sur cent dix.
                app.tool_open.push(f);
            }
            Ok(Box::new(app))
        }),
    )
}

fn native_options(screenshot: bool) -> eframe::NativeOptions {
    #[allow(unused_mut)]
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("ReelScope")
        .with_inner_size([1360.0, 820.0])
        .with_min_inner_size([1100.0, 680.0])
        .with_active(!screenshot);
    #[cfg(target_os = "windows")]
    if screenshot {
        viewport = viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);
    }
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    #[cfg(target_os = "macos")]
    if screenshot {
        use winit::platform::macos::EventLoopBuilderExtMacOS;
        options.event_loop_builder = Some(Box::new(|builder| {
            builder.with_activate_ignoring_other_apps(false);
        }));
    }
    options
}

fn install_fonts(ctx: &egui::Context) {
    // Prefer the system's humanist sans when available; fall back to egui's fonts.
    let candidates = [
        "/System/Library/Fonts/SFNS.ttf",
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts.font_data.insert(
                "system-sans".to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(egui::FontFamily::Proportional)
                .or_default()
                .insert(0, "system-sans".to_owned());
            ctx.set_fonts(fonts);
            return;
        }
    }
}
