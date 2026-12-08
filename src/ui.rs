use crate::app::{open_external, pick_json_file, pick_media_files, App, Page, ReportRange, StatusFilter};
use crate::model::{
    date_str, ellipsis, first_sentence, french_date_long, french_date_short, now_epoch,
    reading_minutes, relative, until_next_sync, word_count, Reel, DAY,
};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Frame, Id, Layout, Margin, Modal, Pos2, Rect, Response,
    RichText, ScrollArea, Sense, Stroke, StrokeKind, Ui, Vec2,
};
use std::collections::BTreeMap;

pub mod theme {
    use eframe::egui::Color32;

    pub const BG: Color32 = Color32::from_rgb(247, 245, 242);
    pub const BG_SOFT: Color32 = Color32::from_rgb(241, 237, 232);
    pub const CARD: Color32 = Color32::from_rgb(255, 254, 252);
    pub const BORDER: Color32 = Color32::from_rgb(232, 226, 218);
    pub const INK: Color32 = Color32::from_rgb(32, 29, 37);
    pub const INK_SOFT: Color32 = Color32::from_rgb(76, 70, 80);
    pub const MUTED: Color32 = Color32::from_rgb(139, 132, 124);
    pub const CORAL: Color32 = Color32::from_rgb(221, 79, 56);
    pub const VIOLET: Color32 = Color32::from_rgb(109, 80, 206);
    pub const TEAL: Color32 = Color32::from_rgb(38, 133, 118);
    pub const GREEN: Color32 = Color32::from_rgb(44, 139, 100);
    pub const AMBER: Color32 = Color32::from_rgb(194, 132, 42);
    pub const BLUE: Color32 = Color32::from_rgb(58, 108, 191);
    pub const PINK: Color32 = Color32::from_rgb(192, 79, 133);
    pub const SIDEBAR: Color32 = Color32::from_rgb(24, 22, 29);
    pub const SIDEBAR_CARD: Color32 = Color32::from_rgb(35, 31, 42);
    pub const SIDEBAR_HOVER: Color32 = Color32::from_rgb(31, 28, 37);
    pub const SIDEBAR_TEXT: Color32 = Color32::from_rgb(245, 242, 248);
    pub const SIDEBAR_MUTED: Color32 = Color32::from_rgb(155, 147, 166);
    pub const SIDEBAR_BORDER: Color32 = Color32::from_rgb(49, 44, 58);
}

use theme::*;

/// Nombre de reels listés par thématique dans le compte rendu. Au-delà, on
/// renvoie vers la bibliothèque : une page de synthèse reste une synthèse.
const THEME_PAGE_SIZE: usize = 6;

/// Commandes qui relancent un navigateur avec le port de débogage.
///
/// Aucune ne quitte l'application : `open -a` sur un navigateur déjà lancé
/// ouvre une fenêtre de plus, sur un navigateur fermé le relance avec sa
/// session intacte. Un `osascript … quit` était la cause réelle de la
/// réauthentification quotidienne — il provoque un arrêt sale (`exit_type:
/// Crashed`), et Chromium efface alors les cookies de session au démarrage
/// suivant. La session Instagram de la personne doit survivre, c'est non
/// négociable.
pub const BROWSER_CMDS: &[(&str, &str)] = &[
    (
        "Brave",
        "open -a \"Brave Browser\" --args --remote-debugging-port=9222",
    ),
    (
        "Chrome",
        "open -a \"Google Chrome\" --args --remote-debugging-port=9222",
    ),
];

/// Commande proposée par défaut : celle du navigateur qui détient la session.
pub fn browser_cmd_for(name: &str) -> &'static str {
    BROWSER_CMDS
        .iter()
        .find(|(n, _)| n.eq_ignore_ascii_case(name))
        .map(|(_, c)| *c)
        .unwrap_or(BROWSER_CMDS[0].1)
}

pub fn install_style(ctx: &egui::Context) {
    let mut style = (*ctx.style_of(egui::Theme::Light)).clone();
    style.text_styles = [
        (egui::TextStyle::Heading, FontId::proportional(24.0)),
        (egui::TextStyle::Body, FontId::proportional(13.5)),
        (egui::TextStyle::Button, FontId::proportional(13.0)),
        (egui::TextStyle::Small, FontId::proportional(11.0)),
        (egui::TextStyle::Monospace, FontId::monospace(12.0)),
    ]
    .into();
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(14.0, 8.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;

    let mut v = egui::Visuals::light();
    v.panel_fill = BG;
    v.window_fill = CARD;
    v.extreme_bg_color = CARD;
    v.faint_bg_color = BG_SOFT;
    v.override_text_color = Some(INK);
    v.hyperlink_color = CORAL;
    v.selection.bg_fill = CORAL;
    v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
    v.window_corner_radius = 18.into();
    v.menu_corner_radius = 12.into();
    v.widgets.noninteractive.bg_fill = CARD;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    v.widgets.inactive.weak_bg_fill = CARD;
    v.widgets.inactive.bg_fill = BG_SOFT;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, INK);
    v.widgets.inactive.corner_radius = 9.into();
    v.widgets.hovered.weak_bg_fill = BG_SOFT;
    v.widgets.hovered.bg_fill = BG_SOFT;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(208, 198, 188));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, INK);
    v.widgets.hovered.corner_radius = 9.into();
    v.widgets.active.weak_bg_fill = BG_SOFT;
    v.widgets.active.bg_stroke = Stroke::new(1.0, CORAL);
    v.widgets.active.fg_stroke = Stroke::new(1.0, INK);
    v.widgets.active.corner_radius = 9.into();
    v.widgets.open.bg_fill = CARD;
    v.widgets.open.bg_stroke = Stroke::new(1.0, BORDER);
    v.widgets.open.corner_radius = 9.into();
    style.visuals = v;
    ctx.set_theme(egui::ThemePreference::Light);
    ctx.set_style_of(egui::Theme::Light, style);
}

fn theme_color(name: &str) -> Color32 {
    match name {
        "Sommeil" => VIOLET,
        "Nutrition" => GREEN,
        "Productivité" => BLUE,
        "Création" => PINK,
        "Business" => AMBER,
        "Santé" => TEAL,
        _ => {
            let sum: usize = name.bytes().map(|b| b as usize).sum();
            [CORAL, VIOLET, TEAL, AMBER, BLUE, PINK][sum % 6]
        }
    }
}

fn tint(c: Color32) -> Color32 {
    let mix = |v: u8| ((v as f32) * 0.10 + 255.0 * 0.90) as u8;
    Color32::from_rgb(mix(c.r()), mix(c.g()), mix(c.b()))
}

impl App {
    pub fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let size = ui.available_size();
        ui.painter().rect_filled(ui.max_rect(), 0, BG);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.allocate_ui_with_layout(
                Vec2::new(238.0, size.y),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    Frame::new()
                        .fill(SIDEBAR)
                        .inner_margin(Margin {
                            left: 18,
                            right: 18,
                            top: 22,
                            bottom: 16,
                        })
                        .show(ui, |ui| {
                            ui.set_min_width(202.0);
                            ui.set_min_height((size.y - 38.0).max(400.0));
                            self.sidebar(ui);
                        });
                },
            );
            ui.allocate_ui_with_layout(
                Vec2::new((size.x - 238.0).max(200.0), size.y),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 8.0);
                    Frame::new()
                        .fill(BG)
                        .inner_margin(Margin {
                            left: 24,
                            right: 24,
                            top: 16,
                            bottom: 12,
                        })
                        .show(ui, |ui| {
                            ui.set_min_width((size.x - 238.0 - 56.0).max(200.0));
                            ui.set_min_height((size.y - 30.0).max(400.0));
                            match self.page {
                                Page::Dashboard => self.dashboard(ui),
                                Page::Reels => self.reels_page(ui),
                                Page::Collections => self.collections_page(ui),
                                Page::Transcribe => self.transcribe_page(ui),
                                Page::Tools => self.tools_page(ui),
                                Page::Report => self.report_page(ui),
                                Page::Settings => self.settings_page(ui),
                            }
                        });
                },
            );
        });

        self.modals(&ctx);
        self.toast_overlay(&ctx);
    }

    // ---------------- sidebar ----------------

    fn sidebar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(36.0, 36.0), Sense::hover());
            let p = ui.painter();
            p.rect_filled(rect, 11, VIOLET);
            p.circle_filled(Pos2::new(rect.right() - 8.0, rect.top() + 8.0), 4.0, CORAL);
            let c = rect.center();
            let tri = vec![
                Pos2::new(c.x - 3.5, c.y - 6.0),
                Pos2::new(c.x + 5.0, c.y),
                Pos2::new(c.x - 3.5, c.y + 6.0),
            ];
            p.add(egui::Shape::convex_polygon(tri, Color32::WHITE, Stroke::NONE));
            ui.add_space(2.0);
            ui.vertical(|ui| {
                ui.label(RichText::new("ReelScope").size(18.0).color(SIDEBAR_TEXT));
                ui.label(
                    RichText::new("Veille locale")
                        .size(10.0)
                        .color(SIDEBAR_MUTED),
                );
            });
        });

        ui.add_space(30.0);
        ui.label(
            RichText::new("ESPACE")
                .size(9.0)
                .color(SIDEBAR_MUTED)
                .extra_letter_spacing(1.2),
        );
        ui.add_space(6.0);

        let mut page = self.page;
        nav_item(ui, &mut page, Page::Dashboard, "Tableau de bord", NavIcon::Grid, None);
        nav_item(
            ui,
            &mut page,
            Page::Reels,
            "Mes reels",
            NavIcon::Play,
            Some(self.store.reels.len()),
        );
        // Les collections sont le rangement naturel de la veille : elles
        // portent le nombre de dossiers retrouvés sur Instagram.
        let n_collections = self
            .store
            .collections()
            .iter()
            .filter(|(n, _)| !n.is_empty())
            .count();
        nav_item(
            ui,
            &mut page,
            Page::Collections,
            "Collections",
            NavIcon::Folder,
            if n_collections > 0 { Some(n_collections) } else { None },
        );
        // L'écran de transcription est le cœur de l'outil : il reste visible
        // dans la navigation, avec le nombre de vidéos encore à traiter.
        let pending = self.store.needing_text_count();
        nav_item(
            ui,
            &mut page,
            Page::Transcribe,
            "Transcription",
            NavIcon::Wave,
            if pending > 0 { Some(pending) } else { None },
        );
        nav_item(ui, &mut page, Page::Report, "Compte rendu", NavIcon::Doc, None);
        // L'écran Outils est le catalogue demandé : les outils dont parlent les
        // réels, rangés par famille. Il porte le nombre d'outils trouvés, qui
        // est la seule mesure qui compte pour cette page.
        let tool_count = self.store.tools_catalogue().len();
        nav_item(
            ui,
            &mut page,
            Page::Tools,
            "Outils",
            NavIcon::Tag,
            if tool_count > 0 { Some(tool_count) } else { None },
        );
        nav_item(ui, &mut page, Page::Settings, "Réglages", NavIcon::Sliders, None);
        if page != self.page {
            self.page = page;
            self.selected = None;
        }

        let remaining = ui.available_height();
        ui.add_space((remaining - 176.0).max(8.0));

        Frame::new()
            .fill(SIDEBAR_CARD)
            .corner_radius(14)
            .inner_margin(14)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(
                    RichText::new("ACTUALISATION")
                        .size(9.0)
                        .color(SIDEBAR_MUTED)
                        .extra_letter_spacing(1.0),
                );
                ui.add_space(5.0);
                ui.label(
                    RichText::new(relative(self.store.last_sync))
                        .size(13.0)
                        .color(SIDEBAR_TEXT),
                );
                ui.label(
                    RichText::new(format!(
                        "Prochaine {}",
                        until_next_sync(self.store.last_sync)
                    ))
                    .size(10.0)
                    .color(SIDEBAR_MUTED),
                );
                ui.add_space(9.0);
                let label = RichText::new("Actualiser Instagram")
                    .size(11.5)
                    .color(SIDEBAR_TEXT);
                let btn = egui::Button::new(label)
                    .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 14))
                    .stroke(Stroke::new(1.0, SIDEBAR_BORDER))
                    .corner_radius(8)
                    .min_size(Vec2::new(ui.available_width(), 30.0));
                if ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    // Ce bouton interroge Instagram, il ne relit pas le dossier
                    // local : c'est ce que la personne attend d'une
                    // « actualisation ». L'ancienne version ne regardait que la
                    // boîte de dépôt, donc ne trouvait jamais rien de neuf.
                    self.start_bridge(ui.ctx());
                }
            });
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(16.0, 16.0), Sense::hover());
            ui.painter()
                .circle_filled(rect.center(), 3.2, Color32::from_rgb(86, 196, 148));
            ui.label(
                RichText::new("Fonctionne en local")
                    .size(10.0)
                    .color(SIDEBAR_MUTED),
            );
        });
    }

    // ---------------- dashboard ----------------

    fn dashboard(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Tableau de bord",
            "Votre veille locale, condensée en un coup d'œil.",
            |ui| {
                if primary_button(ui, "+  Ajouter un reel").clicked() {
                    self.open_new();
                }
            },
        );
        ui.add_space(10.0);

        ScrollArea::vertical()
            .id_salt("dash-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let total = self.store.reels.len();
                let useful = self.store.useful_count();
                let breakdown = self.store.themed_breakdown();
                // « À classer » et « Sans contenu exploitable » sont des états,
                // pas des thématiques : les compter comme telles annonçait
                // « 13 thématiques » alors qu'il n'y en avait que 11.
                let real_themes = breakdown
                    .iter()
                    .filter(|(n, _)| n != "À classer" && n != "Sans contenu exploitable")
                    .count();
                let pct = if total > 0 { useful * 100 / total } else { 0 };
                let gap = 14.0;
                let w = (ui.available_width() - gap * 3.0) / 4.0;

                ui.horizontal(|ui| {
                    stat_card(ui, w, "REELS SUIVIS", &total.to_string(), "dans votre bibliothèque", CORAL);
                    ui.add_space(gap - 8.0);
                    stat_card(
                        ui,
                        w,
                        "TEXTE EXPLOITABLE",
                        &format!("{pct} %"),
                        &format!("{useful} sur {total} reels"),
                        GREEN,
                    );
                    ui.add_space(gap - 8.0);
                    stat_card(
                        ui,
                        w,
                        "THÉMATIQUES",
                        &real_themes.to_string(),
                        "pour trier la veille",
                        VIOLET,
                    );
                    ui.add_space(gap - 8.0);
                    // La transcription locale est la fonction centrale : elle
                    // mérite la quatrième carte, pas une explication cachée
                    // dans les réglages.
                    let engine_ready = self.transcriber.ready();
                    let audio_total = self
                        .store
                        .reels
                        .iter()
                        .filter(|r| !r.source.is_empty())
                        .count();
                    stat_card(
                        ui,
                        w,
                        "TRANSCRIPTION",
                        if engine_ready { "Prête" } else { "Hors service" },
                        &if engine_ready {
                            format!("{} vidéo(s) locale(s)", audio_total)
                        } else {
                            "moteur introuvable".to_string()
                        },
                        if engine_ready { GREEN } else { AMBER },
                    );
                });

                ui.add_space(9.0);
                let full = ui.available_width();
                let left_w = ((full - 12.0) * 0.60).floor();
                let right_w = full - 12.0 - left_w;
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.theme_card(ui, left_w, &breakdown);
                        },
                    );
                    ui.add_space(6.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.recent_card(ui, right_w);
                        },
                    );
                });

                ui.add_space(9.0);
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(left_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.highlights_card(ui, left_w);
                        },
                    );
                    ui.add_space(6.0);
                    ui.allocate_ui_with_layout(
                        Vec2::new(right_w, 0.0),
                        Layout::top_down(Align::Min),
                        |ui| {
                            self.transcribe_card(ui, right_w);
                        },
                    );
                });

                // Dernière bande : l'actualisation et l'avancement tiennent sur
                // UNE ligne. Deux cartes empilées ici dépassaient la fenêtre et
                // coupaient les boutons en bas de l'écran.
                ui.add_space(9.0);
                self.status_strip(ui, full);

                ui.add_space(6.0);
            });
    }

    fn theme_card(&self, ui: &mut Ui, width: f32, themes: &[(String, usize)]) {
        card(ui, width, |ui| {
            // Le graphique porte sur les reels *transcrits* (dont ceux sans
            // contenu exploitable, volontairement visibles) : l'intitulé doit
            // le dire, sinon les pourcentages contredisaient la carte
            // « Texte exploitable » juste au-dessus.
            let transcribed: usize = themes.iter().map(|(_, c)| *c).sum();
            section_header(
                ui,
                "Répartition par thématique",
                Some(&format!("sur {transcribed} reels transcrits")),
            );
            ui.add_space(7.0);
            if themes.is_empty() {
                empty_hint(ui, "Ajoutez un premier reel pour voir vos thématiques.");
                return;
            }
            let total: usize = themes.iter().map(|(_, c)| *c).sum();
            let max = themes.iter().map(|(_, c)| *c).max().unwrap_or(1);
            for (name, count) in themes.iter().take(6) {
                let (rect, _) =
                    ui.allocate_exact_size(Vec2::new(ui.available_width(), 29.0), Sense::hover());
                let p = ui.painter();
                let color = theme_color(name);
                p.circle_filled(Pos2::new(rect.left() + 4.0, rect.top() + 9.0), 4.0, color);
                p.text(
                    Pos2::new(rect.left() + 15.0, rect.top() + 2.0),
                    Align2::LEFT_TOP,
                    name,
                    FontId::proportional(12.5),
                    INK,
                );
                let right = if total > 0 { count * 100 / total } else { 0 };
                p.text(
                    Pos2::new(rect.right(), rect.top() + 2.0),
                    Align2::RIGHT_TOP,
                    format!("{count}  ·  {right} %"),
                    FontId::proportional(11.0),
                    MUTED,
                );
                let bar = Rect::from_min_size(
                    Pos2::new(rect.left(), rect.top() + 21.0),
                    Vec2::new(rect.width(), 5.0),
                );
                p.rect_filled(bar, 3, BG_SOFT);
                let frac = *count as f32 / max.max(1) as f32;
                p.rect_filled(
                    Rect::from_min_size(bar.min, Vec2::new((bar.width() * frac).max(6.0), 5.0)),
                    3,
                    color,
                );
            }
            // Où se trouve le reste de la bibliothèque : sans cette ligne,
            // « 31 % » se lit comme un échec alors que la cause est simplement
            // que les vidéos n'ont pas encore été transcrites. Une seule ligne,
            // car le détail complete vit sur la page « Mes reels » et dans le
            // compte rendu ; ici on veut tenir dans la fenêtre sans déborder.
            let total = self.store.reels.len();
            let awaiting = self.store.awaiting_text_count();
            let ambiguous = self.store.ambiguous_count();
            let noise = self.store.noise_count();
            let rest = (total as i64 - self.store.useful_count() as i64).max(0);
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!(
                    "Hors graphique : {rest} reels, dont {awaiting} sans texte, \
                     {ambiguous} à la thématique indécise et {noise} sans information."
                ))
                .size(10.0)
                .color(MUTED),
            );
        });
    }

    fn recent_card(&mut self, ui: &mut Ui, width: f32) {
        let recent: Vec<Reel> = self.store.latest(4).into_iter().cloned().collect();
        let mut goto: Option<u64> = None;
        card(ui, width, |ui| {
            section_header(ui, "Derniers ajouts", Some("les plus récents"));
            ui.add_space(6.0);
            if recent.is_empty() {
                empty_hint(ui, "Aucun reel pour l'instant. Ajoutez le premier.");
                return;
            }
            for r in &recent {
                let (rect, resp) = ui.allocate_exact_size(
                    Vec2::new(ui.available_width(), 55.0),
                    Sense::click(),
                );
                if resp.hovered() {
                    ui.painter().rect_filled(rect, 9, BG_SOFT);
                }
                if resp.clicked() {
                    goto = Some(r.id);
                }
                let p = ui.painter();
                let color = theme_color(&r.theme);
                p.circle_filled(Pos2::new(rect.left() + 6.0, rect.top() + 17.0), 4.0, color);
                p.text(
                    Pos2::new(rect.left() + 18.0, rect.top() + 8.0),
                    Align2::LEFT_TOP,
                    ellipsis(&r.display_title(), 34),
                    FontId::proportional(12.5),
                    INK,
                );
                p.text(
                    Pos2::new(rect.left() + 18.0, rect.top() + 27.0),
                    Align2::LEFT_TOP,
                    format!("{}  ·  {}", r.theme, french_date_short(r.epoch())),
                    FontId::proportional(10.5),
                    MUTED,
                );
                p.text(
                    Pos2::new(rect.right() - 2.0, rect.top() + 8.0),
                    Align2::RIGHT_TOP,
                    relative(r.epoch()),
                    FontId::proportional(10.0),
                    MUTED,
                );
                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        });
        if let Some(id) = goto {
            self.page = Page::Reels;
            self.selected = Some(id);
        }
    }

    fn highlights_card(&mut self, ui: &mut Ui, width: f32) {
        // On ne retient que ce qui a un contenu lisible et une thématique :
        // sinon « À retenir » affichait des sous-titres de plateforme.
        let items: Vec<Reel> = self
            .store
            .latest(30)
            .into_iter()
            .filter(|r| r.transcribed() && !r.noisy() && r.theme != "À classer")
            .take(2)
            .cloned()
            .collect();
        let mut open_report = false;
        card(ui, width, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("À retenir").size(14.5).color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if link_button(ui, "Voir le compte rendu →").clicked() {
                        open_report = true;
                    }
                });
            });
            ui.add_space(6.0);
            if items.is_empty() {
                empty_hint(ui, "Les résumés apparaîtront ici dès qu'un reel est transcrit.");
                return;
            }
            for r in &items {
                ui.horizontal_top(|ui| {
                    ui.add_space(2.0);
                    let (rect, _) =
                        ui.allocate_exact_size(Vec2::new(8.0, 18.0), Sense::hover());
                    ui.painter()
                        .circle_filled(rect.center(), 3.5, theme_color(&r.theme));
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(ellipsis(&r.display_title(), 52)).size(12.5).color(INK));
                        ui.label(
                            RichText::new(ellipsis(&first_sentence(&r.summary), 110))
                                .size(11.0)
                                .color(MUTED),
                        );
                    });
                });
                ui.add_space(3.0);
            }
        });
        if open_report {
            self.page = Page::Report;
        }
    }

    /// Bande de pied de tableau de bord : actualisation et avancement, en une
    /// seule ligne compacte qui reste visible sans défilement.
    fn status_strip(&mut self, ui: &mut Ui, width: f32) {
        let total = self.store.reels.len();
        let done = self.store.transcribed_count();
        let pending = self.store.needing_text_count();
        let mut sync_now = false;
        let mut open_inbox = false;
        card(ui, width, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new("ACTUALISATION")
                            .size(9.0)
                            .color(MUTED)
                            .extra_letter_spacing(1.0),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Toutes les 24 h · {}",
                            relative(self.store.last_sync)
                        ))
                        .size(12.0)
                        .color(INK),
                    );
                    ui.label(
                        RichText::new(format!(
                            "Prochaine {} · boîte de dépôt locale",
                            until_next_sync(self.store.last_sync)
                        ))
                        .size(10.0)
                        .color(MUTED),
                    );
                });
                ui.add_space(16.0);
                if ghost_button(ui, "Actualiser", 104.0).clicked() {
                    sync_now = true;
                }
                ui.add_space(4.0);
                if link_button(ui, "Ouvrir la boîte").clicked() {
                    open_inbox = true;
                }

                ui.add_space(12.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        RichText::new("AVANCEMENT")
                            .size(9.0)
                            .color(MUTED)
                            .extra_letter_spacing(1.0),
                    );
                    let (bar, _) = ui.allocate_exact_size(Vec2::new(180.0, 7.0), Sense::hover());
                    let frac = if total > 0 {
                        done as f32 / total as f32
                    } else {
                        0.0
                    };
                    ui.painter().rect_filled(bar, 4, BG_SOFT);
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            bar.min,
                            Vec2::new((bar.width() * frac).max(4.0), 7.0),
                        ),
                        4,
                        VIOLET,
                    );
                    ui.label(
                        RichText::new(format!(
                            "{done} / {total} condensés · {pending} en attente"
                        ))
                        .size(10.0)
                        .color(MUTED),
                    );
                });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    // Le bouton reste visible même quand la file est vide :
                    // c'est l'action principale de l'outil, et son absence
                    // laissait croire qu'il n'y avait rien à faire.
                    let label = if pending > 0 { "Transcrire la file" } else { "Transcription" };
                    if primary_button(ui, label).clicked() {
                        self.page = Page::Transcribe;
                    }
                });
            });
        });
        if sync_now {
            let n = self.store.sync();
            self.toast(if n > 0 {
                format!("Actualisation : {n} nouveau(x) reel(s).")
            } else {
                "Actualisation terminée, rien de neuf.".to_string()
            });
        }
        if open_inbox {
            let _ = std::fs::create_dir_all(&self.store.inbox);
            open_external(&self.store.inbox.to_string_lossy());
        }
    }

    fn transcribe_card(&mut self, ui: &mut Ui, width: f32) {
        let mut pending = self.store.pending_media();
        pending.extend(self.store.pending_urls());
        // Le chiffre affiché ici doit être celui du menu et de la barre de
        // progression, sinon l'écran annonce deux totaux différents pour la
        // même file. `needing_text_count` est la mesure de référence ; on
        // complète la file avec les réels qu'il compte et qui n'ont ni fichier
        // ni lien exploitable, pour que « Tout transcrire » les traite aussi.
        let total = self.store.needing_text_count();
        if pending.len() < total {
            let known: Vec<u64> = pending.clone();
            for r in self.store.reels.iter() {
                if pending.len() >= total {
                    break;
                }
                if !r.transcribed()
                    && r.skip.is_empty()
                    && !known.contains(&r.id)
                {
                    pending.push(r.id);
                }
            }
        }
        let ready = self.transcriber.ready();
        let mut go = false;
        let mut pick = false;
        card(ui, width, |ui| {
            ui.label(
                RichText::new("TRANSCRIPTION")
                    .size(9.0)
                    .color(MUTED)
                    .extra_letter_spacing(1.0),
            );
            ui.label(RichText::new("Vos vidéos en texte").size(16.0).color(INK));
            ui.add_space(6.0);
            if !ready {
                ui.label(
                    RichText::new("Le moteur local est introuvable sur cet ordinateur.")
                        .size(11.0)
                        .color(AMBER),
                );
                return;
            }
            if pending.is_empty() {
                ui.label(
                    RichText::new(
                        "Aucune vidéo en attente. Déposez un reel enregistré pour l'écouter et le transcrire ici.",
                    )
                    .size(11.0)
                    .color(INK_SOFT),
                );
            } else {
                let files = self.store.pending_media().len();
                ui.label(
                    RichText::new(if files > 0 {
                        format!(
                            "{files} fichier{} déposé{} en attente de transcription, et {} reel{} à récupérer par lien.",
                            if files > 1 { "s" } else { "" },
                            if files > 1 { "s" } else { "" },
                            pending.len().saturating_sub(files),
                            if pending.len().saturating_sub(files) > 1 { "s" } else { "" }
                        )
                    } else {
                        format!(
                            "{} reel{} en attente : liens Instagram et textes à coller. L'écoute d'un lien prend une à trois minutes.",
                            pending.len(),
                            if pending.len() > 1 { "s" } else { "" }
                        )
                    })
                    .size(11.0)
                    .color(INK_SOFT),
                );
            }
            ui.add_space(9.0);
            ui.horizontal(|ui| {
                let label = if pending.is_empty() {
                    "Ouvrir la transcription"
                } else {
                    "Tout transcrire"
                };
                if primary_button(ui, label).clicked() {
                    go = true;
                }
                let w = if pending.is_empty() { 170.0 } else { 132.0 };
                if ghost_button(ui, "Déposer une vidéo", w).clicked() {
                    pick = true;
                }
            });
        });
        if go {
            // Un clic sans file ne doit pas lancer un lot vide : on ouvre
            // l'écran, où la récupération et le dépôt restent accessibles.
            if pending.is_empty() {
                self.page = Page::Transcribe;
            } else {
                self.transcribe_many(pending, ui.ctx());
                self.page = Page::Transcribe;
            }
        }
        if pick {
            self.page = Page::Transcribe;
        }
    }

    // ---------------- reels ----------------

    fn filtered_reels(&self) -> Vec<Reel> {
        let q = self.query.to_lowercase();
        // Découpage en mots : « claude api » doit trouver un réel qui parle des
        // deux, même à des endroits différents du transcript. Une recherche par
        // sous-chaîne brute ne trouvait que la séquence exacte, ce qui rendait
        // la barre inutilisable sur 1 845 fiches.
        let terms: Vec<&str> = q.split_whitespace().filter(|t| t.len() >= 2).collect();
        let mut v: Vec<Reel> = self
            .store
            .reels
            .iter()
            .filter(|r| {
                self.theme_filter
                    .as_ref()
                    .map(|t| &r.theme == t)
                    .unwrap_or(true)
            })
            .filter(|r| {
                self.collection_filter
                    .as_ref()
                    .map(|c| r.collection.split('|').any(|x| x == c))
                    .unwrap_or(true)
            })
            .filter(|r| match self.status_filter {
                StatusFilter::All => true,
                StatusFilter::Done => r.transcribed(),
                StatusFilter::Todo => !r.transcribed(),
                StatusFilter::Unseen => !r.seen,
            })
            .filter(|r| {
                if terms.is_empty() {
                    return true;
                }
                // Le texte cherché une fois : évite de recalculer le
                //.toLowerCase() quatre fois par réel et par terme.
                let hay = format!(
                    "{} {} {} {}",
                    r.display_title(), r.author, r.theme, r.transcript
                )
                .to_lowercase();
                terms.iter().all(|t| hay.contains(t))
            })
            .cloned()
            .collect();
        v.sort_by(|a, b| b.epoch().cmp(&a.epoch()).then(b.id.cmp(&a.id)));
        v
    }

    fn reels_page(&mut self, ui: &mut Ui) {
        let total = self.store.reels.len();
        // Même définition que le badge du menu et la file de transcription :
        // sinon l'en-tête annonçait 1 186 et le menu 1 178 pour la même chose.
        let todo = self.store.needing_text_count();
        page_header(
            ui,
            "Mes reels",
            &format!("{total} reels rassemblés · {todo} à transcrire"),
            |ui| {
                if primary_button(ui, "+  Ajouter un reel").clicked() {
                    self.open_new();
                }
            },
        );
        ui.add_space(14.0);

        ui.horizontal(|ui| {
            let search = egui::TextEdit::singleline(&mut self.query)
                .hint_text("Rechercher un titre, un auteur, un mot…")
                .desired_width(300.0)
                .margin(Margin::symmetric(12, 8));
            ui.add(search);
            ui.add_space(10.0);
            if chip(ui, "Tous les statuts", self.status_filter == StatusFilter::All, INK).clicked() {
                self.status_filter = StatusFilter::All;
            }
            if chip(ui, "Transcrits", self.status_filter == StatusFilter::Done, GREEN).clicked() {
                self.status_filter = StatusFilter::Done;
            }
            if chip(ui, "À transcrire", self.status_filter == StatusFilter::Todo, AMBER).clicked() {
                self.status_filter = StatusFilter::Todo;
            }
            // Filtre « non lus » : le plus utile passé quelques centaines de
            // fiches. Placé après les autres parce qu'il sert une fois le
            // classement fait, pas pendant.
            let unseen = self.store.reels.iter().filter(|r| !r.seen).count();
            if chip(ui, &format!("Non vus {unseen}"), self.status_filter == StatusFilter::Unseen, CORAL).clicked() {
                self.status_filter = StatusFilter::Unseen;
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let n = self.filtered_reels().len();
                ui.label(RichText::new(format!("{n} résultat(s)")).size(11.0).color(MUTED));
            });
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            if chip(ui, "Toutes les thématiques", self.theme_filter.is_none(), INK).clicked() {
                self.theme_filter = None;
            }
            let themes = self.store.themes();
            for (name, count) in themes.iter() {
                if chip(
                    ui,
                    &format!("{name} {count}"),
                    self.theme_filter.as_deref() == Some(name.as_str()),
                    theme_color(name),
                )
                .clicked()
                {
                    self.theme_filter = Some(name.clone());
                }
            }
        });

        // Collections Instagram : seule la collecte par collection les connaît.
        // Ce filtre permet enfin de revenir à une collection précise, au lieu
        // de tout voir mélangé dans « Toutes les publications ».
        let collections = self.store.collections();
        if collections.len() > 1 || collections.iter().any(|(n, _)| !n.is_empty()) {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new("Collection").size(9.5).color(MUTED));
                if chip(ui, "Toutes", self.collection_filter.is_none(), TEAL).clicked() {
                    self.collection_filter = None;
                }
                for (name, count) in collections.iter().filter(|(n, _)| !n.is_empty()) {
                    if chip(
                        ui,
                        &format!("{name} {count}"),
                        self.collection_filter.as_deref() == Some(name.as_str()),
                        TEAL,
                    )
                    .clicked()
                    {
                        self.collection_filter = Some(name.clone());
                    }
                }
            });
        }
        ui.add_space(10.0);

        let list = self.filtered_reels();
        if self.selected.is_none() || !list.iter().any(|r| Some(r.id) == self.selected) {
            self.selected = list.first().map(|r| r.id);
        }
        let h = ui.available_height().max(200.0);
        let full = ui.available_width();
        let list_w = 372.0_f32.min(full * 0.45);
        let detail_w = full - list_w - 14.0;
        let mut clicked: Option<u64> = None;

        ui.horizontal_top(|ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(list_w, h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_height(h);
                    ScrollArea::vertical()
                        .id_salt("reel-list")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if list.is_empty() {
                                Frame::new()
                                    .fill(CARD)
                                    .stroke(Stroke::new(1.0, BORDER))
                                    .corner_radius(14)
                                    .inner_margin(20)
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new("Aucun reel ne correspond à ces filtres.")
                                                .size(12.5)
                                                .color(MUTED),
                                        );
                                    });
                            }
                            for r in &list {
                                let selected = self.selected == Some(r.id);
                                let (rect, resp) = ui.allocate_exact_size(
                                    Vec2::new(ui.available_width(), 96.0),
                                    Sense::click(),
                                );
                                if resp.clicked() {
                                    clicked = Some(r.id);
                                }
                                let p = ui.painter();
                                p.rect_filled(
                                    rect,
                                    12,
                                    if selected {
                                        tint(theme_color(&r.theme))
                                    } else if resp.hovered() {
                                        BG_SOFT
                                    } else {
                                        CARD
                                    },
                                );
                                p.rect_stroke(
                                    rect,
                                    12,
                                    Stroke::new(
                                        if selected { 1.5 } else { 1.0 },
                                        if selected {
                                            theme_color(&r.theme)
                                        } else {
                                            BORDER
                                        },
                                    ),
                                    StrokeKind::Inside,
                                );
                                let x = rect.left() + 14.0;
                                p.text(
                                    Pos2::new(x, rect.top() + 12.0),
                                    Align2::LEFT_TOP,
                                    ellipsis(&r.display_title(), 40),
                                    FontId::proportional(13.0),
                                    INK,
                                );
                                p.text(
                                    Pos2::new(x, rect.top() + 33.0),
                                    Align2::LEFT_TOP,
                                    format!(
                                        "{}  ·  {}",
                                        ellipsis(&r.author, 18),
                                        french_date_short(r.epoch())
                                    ),
                                    FontId::proportional(10.5),
                                    MUTED,
                                );
                                p.text(
                                    Pos2::new(x, rect.top() + 53.0),
                                    Align2::LEFT_TOP,
                                    ellipsis(
                                        if r.transcribed() {
                                            &r.summary
                                        } else {
                                            "Transcription à venir."
                                        },
                                        62,
                                    ),
                                    FontId::proportional(10.5),
                                    INK_SOFT,
                                );
                                let color = theme_color(&r.theme);
                                p.text(
                                    Pos2::new(x, rect.bottom() - 13.0),
                                    Align2::LEFT_BOTTOM,
                                    &r.theme,
                                    FontId::proportional(10.0),
                                    color,
                                );
                                p.circle_filled(
                                    Pos2::new(rect.right() - 14.0, rect.bottom() - 18.0),
                                    3.0,
                                    if r.transcribed() { GREEN } else { AMBER },
                                );
                                resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                            }
                            ui.add_space(4.0);
                        });
                },
            );
            ui.add_space(8.0);
            ui.allocate_ui_with_layout(
                Vec2::new(detail_w, h),
                Layout::top_down(Align::Min),
                |ui| {
                    ui.set_height(h);
                    let current = self
                        .selected
                        .and_then(|id| self.store.reels.iter().find(|r| r.id == id))
                        .cloned();
                    if let Some(r) = current {
                        self.detail(ui, &r, detail_w, h);
                    } else {
                        card(ui, detail_w, |ui| {
                            ui.set_min_height(260.0);
                            empty_hint(ui, "Sélectionnez un reel pour lire sa transcription et son résumé.");
                        });
                    }
                },
            );
        });

        if let Some(id) = clicked {
            self.selected = Some(id);
        }
    }

    fn detail(&mut self, ui: &mut Ui, r: &Reel, width: f32, height: f32) {
        let mut edit = false;
        let mut delete = false;
        let mut open = false;
        let mut copy = false;
        let mut toggle_seen = false;
        let mut transcribe = false;
        card(ui, width, |ui| {
            ScrollArea::vertical()
                .id_salt("detail-scroll")
                .auto_shrink([false, false])
                .max_height(height - 40.0)
                .show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        let controls_w = 250.0;
                        let title_w = (ui.available_width() - controls_w).max(220.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(title_w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(title_w);
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(RichText::new(r.display_title()).size(19.0).color(INK));
                                ui.label(
                                    RichText::new(format!(
                                        "{}  ·  {}  ·  {}",
                                        if r.author.is_empty() {
                                            "Auteur inconnu"
                                        } else {
                                            &r.author
                                        },
                                        french_date_long(r.epoch()),
                                        if r.seconds > 0 {
                                            format!("{} s", r.seconds)
                                        } else {
                                            "durée inconnue".to_string()
                                        }
                                    ))
                                    .size(11.0)
                                    .color(MUTED),
                                );
                            },
                        );
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            if primary_button(ui, "Ouvrir").clicked() {
                                open = true;
                            }
                            if ghost_button(ui, "Modifier", 78.0).clicked() {
                                edit = true;
                            }
                            if ghost_button(ui, "Supprimer", 82.0).clicked() {
                                delete = true;
                            }
                            // Marquer lu/non lu. Le libellé dit l'état ACTUEL
                            // et l'action : « Vu ✓ » signifie déjà lu, donc le
                            // clic le démarque. Ouvrir un réel le marque
                            // automatiquement — sans ça il faudrait deux
                            // gestes pour la même intention.
                            let label = if r.seen { "✓ Vu" } else { "Marquer vu" };
                            if ghost_button(ui, label, 96.0).clicked() {
                                toggle_seen = true;
                            }
                        });
                    });
                    ui.add_space(10.0);
                    ui.horizontal_wrapped(|ui| {
                        pill(ui, &r.theme, theme_color(&r.theme));
                        if r.auto_transcribed() {
                            pill(ui, "Transcrit automatiquement", GREEN);
                        } else if r.transcribed() {
                            pill(ui, "Texte collé", GREEN);
                        } else {
                            pill(ui, "À transcrire", AMBER);
                        }
                        if !r.source.is_empty() {
                            pill(ui, "Vidéo locale", BLUE);
                        }
                        pill(
                            ui,
                            &format!("{} mots", word_count(&r.transcript)),
                            INK_SOFT,
                        );
                        pill(
                            ui,
                            &format!("~{} min de lecture", reading_minutes(&r.transcript)),
                            INK_SOFT,
                        );
                        if r.demo {
                            pill(ui, "Exemple", MUTED);
                        }
                    });
                    ui.add_space(12.0);

                    if r.transcribed() {
                        Frame::new()
                            .fill(tint(CORAL))
                            .corner_radius(12)
                            .inner_margin(14)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("RÉSUMÉ CONDENSÉ")
                                            .size(9.0)
                                            .color(CORAL)
                                            .extra_letter_spacing(1.0),
                                    );
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if link_button(ui, "Copier").clicked() {
                                            copy = true;
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(&r.summary).size(13.0).color(INK),
                                );
                                if !r.tags.is_empty() {
                                    ui.add_space(8.0);
                                    ui.horizontal_wrapped(|ui| {
                                        for t in &r.tags {
                                            pill(ui, t, VIOLET);
                                        }
                                    });
                                }
                            });
                        ui.add_space(12.0);
                        if !r.points.is_empty() {
                            ui.label(
                                RichText::new("Points clés")
                                    .size(13.0)
                                    .color(INK),
                            );
                            ui.add_space(4.0);
                            for p in &r.points {
                                bullet_line(ui, p);
                            }
                            ui.add_space(10.0);
                        }
                    } else {
                        Frame::new()
                            .fill(tint(AMBER))
                            .corner_radius(12)
                            .inner_margin(14)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.label(
                                    RichText::new("Transcription manquante")
                                        .size(12.5)
                                        .color(INK),
                                );
                                ui.label(
                                    RichText::new(
                                        "Collez le texte dit dans la vidéo pour obtenir automatiquement un résumé et des mots-clés.",
                                    )
                                    .size(11.5)
                                    .color(INK_SOFT),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    if ghost_button(ui, "Coller la transcription", 190.0).clicked() {
                                        edit = true;
                                    }
                                    if !r.source.is_empty() {
                                        ui.add_space(4.0);
                                        if primary_button(ui, "Transcrire la vidéo").clicked() {
                                            transcribe = true;
                                        }
                                    }
                                });
                            });
                        ui.add_space(12.0);
                    }

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Transcription").size(13.0).color(INK));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} mots · {} min",
                                    word_count(&r.transcript),
                                    reading_minutes(&r.transcript)
                                ))
                                .size(10.0)
                                .color(MUTED),
                            );
                        });
                    });
                    ui.add_space(4.0);
                    if r.transcribed() {
                        Frame::new()
                            .fill(BG_SOFT)
                            .corner_radius(10)
                            .inner_margin(12)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&r.transcript).size(12.0).color(INK_SOFT),
                                    )
                                    .selectable(true)
                                    .wrap(),
                                );
                            });
                    } else {
                        ui.label(
                            RichText::new("Aucun texte pour ce reel.")
                                .size(11.5)
                                .color(MUTED),
                        );
                    }
                    if !r.url.trim().is_empty() {
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Source").size(11.0).color(MUTED));
                            if link_button(ui, &ellipsis(&r.url, 70)).clicked() {
                                open = true;
                            }
                        });
                    }
                });
        });
        if edit {
            self.open_edit(r.id);
        }
        if transcribe {
            self.transcribe_many(vec![r.id], ui.ctx());
            self.page = Page::Transcribe;
        }
        if delete {
            self.confirm_delete = Some(r.id);
        }
        if open {
            open_external(&r.url);
            // Ouvrir = lire. Sans ce marquage automatique, l'utilisateur devrait
            // faire deux gestes pour une seule intention, et le filtre
            // « Non vus » deviendrait faux à mesure qu'il consulte.
            if !r.seen {
                if let Some(item) = self.store.reels.iter_mut().find(|x| x.id == r.id) {
                    item.seen = true;
                }
                self.store.save();
            }
        }
        if copy {
            ui.ctx().copy_text(r.summary.clone());
            self.toast("Résumé copié dans le presse-papiers.");
        }
        if toggle_seen {
            let now = !r.seen;
            if let Some(item) = self.store.reels.iter_mut().find(|x| x.id == r.id) {
                item.seen = now;
            }
            self.store.save();
            self.toast(if now { "Marqué comme vu." } else { "Marqué comme non vu." });
        }
    }

    // ---------------- transcription ----------------

    fn transcribe_page(&mut self, ui: &mut Ui) {
        // Une seule liste d'attente pour tout l'écran : fichiers déposés et
        // liens de reels. Le menu, le bouton et la liste affichent donc
        // forcément le même total.
        let mut pending = self.store.pending_media();
        pending.extend(self.store.pending_urls());
        let pending_total = self.store.needing_text_count();
        let total_media = self
            .store
            .reels
            .iter()
            .filter(|r| !r.source.is_empty())
            .count();
        let done = self
            .store
            .reels
            .iter()
            .filter(|r| !r.source.is_empty() && r.transcribed())
            .count();
        page_header(
            ui,
            "Transcription",
            "Vos vidéos, écoutées sur cet ordinateur et mises en texte.",
            |_ui| {},
        );
        ui.add_space(12.0);

        ScrollArea::vertical()
            .id_salt("transcribe-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // --- récupération des nouveaux réels ---------------------
                //
                // Ce bouton manquait : sans lui, les réels ajoutés sur
                // Instagram depuis le dernier import n'avaient aucun chemin
                // pour entrer dans la bibliothèque. « Actualiser » ne scanne
                // que la boîte de dépôt locale.
                let full = ui.available_width();
                let mut fetch = false;
                card(ui, full, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Récupérer mes nouveaux réels")
                                    .size(16.0)
                                    .color(INK),
                            );
                            ui.label(
                                RichText::new(
                                    "Lit la page « Enregistré » dans le navigateur où vous êtes connecté, et ajoute les réels qui manquent. Rien n'est saisi : votre session fait tout.",
                                )
                                .size(11.0)
                                .color(INK_SOFT),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let busy = self.bridge.running();
                            let label = if busy { "Récupération…" } else { "Récupérer maintenant" };
                            let btn = egui::Button::new(
                                RichText::new(label).size(11.5).color(Color32::WHITE),
                            )
                            .fill(if busy { MUTED } else { BLUE })
                            .stroke(Stroke::NONE)
                            .corner_radius(10)
                            .min_size(Vec2::new(0.0, 34.0));
                            if ui.add_enabled(!busy, btn).clicked() {
                                fetch = true;
                            }
                        });
                    });
                    ui.add_space(8.0);
                    // État de la dernière tentative : sans ce retour, un clic
                    // restait sans effet visible pendant plusieurs minutes.
                    let port_open =
                        crate::app::bridge_port_open() || self.bridge.running();
                    match &self.bridge.state {
                        crate::app::BridgeState::Idle => {
                            ui.label(
                                RichText::new(if crate::app::bridge_ready() {
                                    if port_open {
                                        "Prêt. Brave répond sur le port de débogage."
                                    } else {
                                        "Le navigateur n'expose pas encore le port de débogage : copiez la commande ci-dessous, collez-la dans le Terminal, puis relancez."
                                    }
                                } else {
                                    "Pont non installé : utilisez l'import du fichier JSON dans les Réglages."
                                })
                                .size(10.5)
                                .color(if port_open { MUTED } else { AMBER }),
                            );
                        }
                        crate::app::BridgeState::Running => {
                            ui.label(
                                RichText::new("Lecture de la page « Enregistré »… cela peut prendre une à trois minutes.")
                                    .size(10.5)
                                    .color(BLUE),
                            );
                            for l in self.bridge.progress.iter().rev().take(3).rev() {
                                ui.label(RichText::new(ellipsis(l, 96)).size(9.5).color(MUTED));
                            }
                        }
                        crate::app::BridgeState::Done { found, imported } => {
                            ui.label(
                                RichText::new(format!(
                                    "✓ {found} réels trouvés, {imported} nouveau(x) ajouté(s) à la bibliothèque."
                                ))
                                .size(10.5)
                                .color(GREEN),
                            );
                        }
                        crate::app::BridgeState::Failed(e) => {
                            ui.label(
                                RichText::new(format!("✗ {e}")).size(10.5).color(CORAL),
                            );
                        }
                    }
                    // La commande apparaît dès que le port manque, pas seulement
                    // après un échec : c'est un prérequis, il se sait avant tout
                    // clic. Un seul bouton la met dans le presse-papiers —
                    // la recopier à la main invite aux fautes sur les
                    // guillemets et le nom de l'application.
                    let show_cmd = !port_open
                        && crate::app::bridge_ready()
                        && matches!(
                            self.bridge.state,
                            crate::app::BridgeState::Idle | crate::app::BridgeState::Failed(_)
                        );
                    if show_cmd {
                        ui.add_space(6.0);
                        let mut clicked = false;
                        Frame::new()
                            .fill(BG_SOFT)
                            .corner_radius(8)
                            .inner_margin(10)
                            .show(ui, |ui| {
                                ui.set_min_width(ui.available_width());
                                // La commande est longue (122 caractères) :
                                // sur une seule ligne avec le bouton à droite,
                                // elle était rognée à « osascri… ». Elle prend
                                // donc toute la largeur, repliée.
                                // La commande affichée est celle du navigateur
                                // qui détient réellement la session. Aucune ne
                                // quitte l'application : un arrêt forcé efface
                                // les cookies de session au redémarrage.
                                let (browser, _) = crate::app::session_browser()
                                    .unwrap_or_else(|| ("Brave".to_string(), "Default".to_string()));
                                let cmd = crate::ui::browser_cmd_for(&browser);
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(cmd).size(9.5).monospace(),
                                    )
                                    .wrap()
                                    .selectable(true),
                                );
                                ui.add_space(6.0);
                                if ghost_button(ui, if self.bridge_copied {
                                    "Copiée ✓"
                                } else {
                                    "Copier la commande"
                                }, 150.0)
                                .clicked()
                                {
                                    ui.ctx().copy_text(cmd.to_string());
                                    clicked = true;
                                }
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!(
                                        "Collez-la dans le Terminal. Elle ouvre {browser} avec le port de débogage sans fermer l'application : votre session Instagram reste intacte.",
                                    ))
                                    .size(9.5)
                                    .color(MUTED),
                                );
                            });
                        if clicked {
                            self.bridge_copied = true;
                        }
                    }
                });
                if fetch {
                    self.start_bridge(ui.ctx());
                }

                ui.add_space(12.0);

                // --- état du moteur -------------------------------------
                let ready = self.transcriber.ready();
                let skipped = self.store.skipped_count();
                let mut retry = false;
                if skipped > 0 {
                    // Reprise des écarts temporaires : un lien Instagram qui
                    // n'a pas répondu à 8 h peut répondre à 14 h. Sans ce
                    // bouton, ces reels étaient perdus définitivement.
                    card(ui, full, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(format!("{skipped} réels écartés"))
                                        .size(14.0)
                                        .color(INK),
                                );
                                ui.label(
                                    RichText::new(
                                        "Faute de piste audio, de silence, de musique, ou d'une réponse d'Instagram. Ceux dont l'échec peut se démentir peuvent être retentés.",
                                    )
                                    .size(10.5)
                                    .color(INK_SOFT),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ghost_button(ui, "Retenter les liens", 152.0).clicked() {
                                    retry = true;
                                }
                            });
                        });
                    });
                    if retry {
                        let n = self.store.retry_skipped(true);
                        self.toast(if n > 0 {
                            format!("{n} réels remis dans la file. Lancez la transcription.")
                        } else {
                            "Aucun écart temporaire à retenter : les autres sont définitifs."
                                .to_string()
                        });
                    }
                    ui.add_space(12.0);
                }
                Frame::new()
                    .fill(if ready { tint(GREEN) } else { tint(AMBER) })
                    .corner_radius(16)
                    .inner_margin(18)
                    .show(ui, |ui| {
                        // Largeur vive, pas `full` : la marge intérieure du
                        // cadre réduit la place disponible, et une largeur
                        // figée faisait déborder le bandeau hors de la carte.
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::hover());
                            ui.painter().circle_filled(
                                rect.center(),
                                4.5,
                                if ready { GREEN } else { AMBER },
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(if ready {
                                        "Moteur de transcription prêt"
                                    } else {
                                        "Moteur de transcription introuvable"
                                    })
                                    .size(14.0)
                                    .color(INK),
                                );
                                ui.label(
                                    RichText::new(if ready {
                                        "Reconnaissance vocale locale : l'écoute et le texte restent sur cet ordinateur. Seule la récupération d'un reel depuis son lien passe par internet."
                                    } else {
                                        "Le fichier du moteur est absent du dossier de l'application."
                                    })
                                    .size(11.0)
                                    .color(INK_SOFT),
                                );
                            });
                        });
                    });

                ui.add_space(12.0);

                // --- dépôt des vidéos -----------------------------------
                card(ui, full, |ui| {
                    ui.set_min_height(150.0);
                    ui.label(
                        RichText::new("Déposer une vidéo ou un fichier audio")
                            .size(16.0)
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(
                            "Glissez vos reels enregistrés sur la fenêtre, ou choisissez-les. Formats : mp4, mov, m4a, mp3, wav. La piste sonore est lue, le reste du fichier n'est pas modifié.",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(10.0);

                    // Zone de dépôt dessinée : le trait pointillé signale
                    // qu'on peut lâcher un fichier ici.
                    let (rect, resp) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), 62.0),
                        Sense::hover(),
                    );
                    let hovered = resp.hovered();
                    let accent = if hovered { BLUE } else { INK_SOFT };
                    ui.painter()
                        .rect_filled(rect.shrink(1.0), 12, tint(BLUE));
                    // Trait pointillé : c'est la convention d'une zone où l'on
                    // dépose, et un simple cadre plein ne se lit pas comme ça.
                    dashed_rect(ui.painter(), rect.shrink(1.0), 12.0, accent);
                    ui.painter().text(
                        Pos2::new(rect.center().x, rect.center().y - 9.0),
                        Align2::CENTER_CENTER,
                        "Glissez une vidéo ou un fichier audio ici",
                        FontId::proportional(12.5),
                        INK,
                    );
                    ui.painter().text(
                        Pos2::new(rect.center().x, rect.center().y + 10.0),
                        Align2::CENTER_CENTER,
                        "mp4 · mov · m4a · mp3 · wav",
                        FontId::proportional(10.0),
                        INK_SOFT,
                    );

                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        if primary_button(ui, "Choisir un fichier").clicked() {
                            let files = pick_media_files();
                            if !files.is_empty() {
                                let mut ids = Vec::new();
                                for f in &files {
                                    if let Ok(id) = self.store.register_media(f) {
                                        ids.push(id);
                                    }
                                }
                                self.transcribe_many(ids, ui.ctx());
                            }
                        }
                        if !pending.is_empty() {
                            ui.add_space(4.0);
                            if ghost_button(
                                ui,
                                &format!("Tout lancer ({pending_total})"),
                                172.0,
                            )
                            .clicked()
                            {
                                self.transcribe_many(pending.clone(), ui.ctx());
                            }
                        } else {
                            // La file est vide : on ne cache pas l'action, on
                            // explique pourquoi. Sans cette phrase, l'écran
                            // ressemblait à une fonction absente.
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!(
                                    "Rien en attente : {} réels ont déjà leur texte. {} ont été écartés (photo, silence, musique).",
                                    self.store.transcribed_count(),
                                    self.store.skipped_count()
                                ))
                                .size(10.5)
                                .color(MUTED),
                            );
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(if total_media == 0 {
                                    "aucun fichier déposé pour l'instant".to_string()
                                } else {
                                    format!(
                                        "fichiers déposés : {done} transcrit{} sur {}",
                                        if done > 1 { "s" } else { "" },
                                        total_media
                                    )
                                })
                                .size(10.5)
                                .color(MUTED),
                            );
                        });
                    });
                });

                // --- file d'attente et avancement ------------------------
                if !self.jobs.is_empty() {
                    ui.add_space(12.0);
                    card(ui, full, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(if self.batch_running {
                                    "Transcription en cours"
                                } else {
                                    "Dernière transcription"
                                })
                                .size(15.0)
                                .color(INK),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let pct = (self.jobs_progress() * 100.0).round() as i32;
                                ui.label(
                                    RichText::new(format!("{pct} %"))
                                        .size(11.5)
                                        .color(INK_SOFT),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        let (bar, _) = ui.allocate_exact_size(
                            Vec2::new(ui.available_width(), 6.0),
                            Sense::hover(),
                        );
                        ui.painter().rect_filled(bar, 3, BG_SOFT);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                bar.min,
                                Vec2::new(
                                    (bar.width() * self.jobs_progress()).max(4.0),
                                    6.0,
                                ),
                            ),
                            3,
                            GREEN,
                        );
                        ui.add_space(10.0);
                        let jobs: Vec<(u64, String, crate::app::JobState)> = self
                            .jobs
                            .iter()
                            .map(|j| (j.id, j.label.clone(), j.state.clone()))
                            .collect();
                        for (id, label, state) in jobs {
                            ui.horizontal_top(|ui| {
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(14.0, 18.0),
                                    Sense::hover(),
                                );
                                let (color, mark) = match &state {
                                    crate::app::JobState::Queued => (MUTED, "·"),
                                    crate::app::JobState::Running => (BLUE, "…"),
                                    crate::app::JobState::Done(_) => (GREEN, "✓"),
                                    crate::app::JobState::Failed(_) => (AMBER, "!"),
                                };
                                ui.painter().text(
                                    rect.center(),
                                    Align2::CENTER_CENTER,
                                    mark,
                                    FontId::proportional(12.0),
                                    color,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        RichText::new(ellipsis(&label, 56))
                                            .size(12.0)
                                            .color(INK),
                                    );
                                    match &state {
                                        crate::app::JobState::Queued => ui.label(
                                            RichText::new("en attente").size(10.0).color(MUTED),
                                        ),
                                        crate::app::JobState::Running => ui.label(
                                            RichText::new("écoute de la piste sonore…")
                                                .size(10.0)
                                                .color(BLUE),
                                        ),
                                        crate::app::JobState::Done(t) => ui.label(
                                            RichText::new(ellipsis(t, 92))
                                                .size(10.0)
                                                .color(MUTED),
                                        ),
                                        crate::app::JobState::Failed(e) => ui.label(
                                            RichText::new(ellipsis(e, 92))
                                                .size(10.0)
                                                .color(CORAL),
                                        ),
                                    };
                                });
                                let _ = id;
                            });
                            ui.add_space(3.0);
                        }
                    });
                }

                // --- reels sans texte ------------------------------------
                ui.add_space(12.0);
                let waiting: Vec<Reel> = self
                    .store
                    .reels
                    .iter()
                    .filter(|r| !r.transcribed() && r.skip.is_empty())
                    .cloned()
                    .collect();
                let mut start: Option<u64> = None;
                let mut open_detail: Option<u64> = None;
                card(ui, full, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("À transcrire").size(15.0).color(INK),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{pending_total} en attente · {} affichés",
                                    waiting.len().min(12)
                                ))
                                .size(10.5)
                                .color(MUTED),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    if waiting.is_empty() {
                        ui.label(
                            RichText::new(
                                "Tout est transcrit. Déposez de nouvelles vidéos pour continuer la veille.",
                            )
                            .size(11.5)
                            .color(MUTED),
                        );
                        return;
                    }
                    for r in waiting.iter().take(12) {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    RichText::new(ellipsis(&r.display_title(), 58))
                                        .size(12.0)
                                        .color(INK),
                                );
                                ui.label(
                                    RichText::new(if !r.source.is_empty() {
                                        "fichier prêt".to_string()
                                    } else if crate::model::is_reel_url(&r.url) {
                                        "lien Instagram · audio à récupérer par internet".to_string()
                                    } else {
                                        "texte à coller à la main".to_string()
                                    })
                                    .size(10.0)
                                    .color(MUTED),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if !r.source.is_empty() {
                                    if ghost_button(ui, "Transcrire", 96.0).clicked() {
                                        start = Some(r.id);
                                    }
                                } else if crate::model::is_reel_url(&r.url) {
                                    if ghost_button(ui, "Transcrire", 96.0).clicked() {
                                        start = Some(r.id);
                                    }
                                } else if ghost_button(ui, "Coller le texte", 118.0).clicked() {
                                    open_detail = Some(r.id);
                                }
                            });
                        });
                        ui.add_space(4.0);
                    }
                });
                if let Some(id) = start {
                    self.transcribe_many(vec![id], ui.ctx());
                }
                if let Some(id) = open_detail {
                    self.page = Page::Reels;
                    self.selected = Some(id);
                    self.open_edit(id);
                }

                ui.add_space(12.0);
                card(ui, full, |ui| {
                    ui.label(
                        RichText::new("Comment ça marche").size(15.0).color(INK),
                    );
                    ui.add_space(4.0);
                    for (i, step) in [
                        "Vous déposez une vidéo (un reel enregistré, par exemple).",
                        "L'application extrait la piste sonore et la transcrit en texte, ici, sans internet.",
                        "Le texte est condensé : résumé, points clés, mots-clés.",
                        "La thématique se déduit du vocabulaire ; vous pouvez la corriger.",
                        "Le compte rendu se met à jour et se lit par thème.",
                    ]
                    .iter()
                    .enumerate()
                    {
                        ui.horizontal_top(|ui| {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 9.0, tint(VIOLET));
                            ui.painter().text(
                                rect.center(),
                                Align2::CENTER_CENTER,
                                (i + 1).to_string(),
                                FontId::proportional(10.0),
                                VIOLET,
                            );
                            ui.label(RichText::new(*step).size(11.5).color(INK_SOFT));
                        });
                    }
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(
                            "Deux limites réelles. La reconnaissance vocale déforme parfois les noms propres et les mots techniques ; le texte reste modifiable. Et Instagram limite les lectures anonymes : certains liens ne répondent pas et sont retentés les jours suivants, quelques-uns à la fois.",
                        )
                        .size(10.5)
                        .color(MUTED),
                    );
                });
                ui.add_space(8.0);
            });
    }

    // ---------------- collections ----------------

    /// Réels rangés par dossier de provenance Instagram.
    ///
    /// Chaque collection est une carte dépliable : son nom, son nombre de
    /// réels, la part déjà transcrite, et la liste de ses réels. C'est la vue
    /// qui répond à « qu'y a-t-il dans mon dossier Ai », sans passer par un
    /// filtre sur une liste de 1894 entrées.
    fn collections_page(&mut self, ui: &mut Ui) {
        let collections = self.store.collections();
        let named: Vec<(String, usize)> = collections
            .iter()
            .filter(|(n, _)| !n.is_empty())
            .cloned()
            .collect();
        let untagged = collections
            .iter()
            .find(|(n, _)| n.is_empty())
            .map(|(_, c)| *c)
            .unwrap_or(0);

        page_header(
            ui,
            "Collections",
            "Vos réels rangés selon le dossier Instagram d'où ils viennent.",
            |_ui| {},
        );
        ui.add_space(10.0);

        let total_tagged: usize = self
            .store
            .reels
            .iter()
            .filter(|r| r.collection.split('|').any(|c| !c.trim().is_empty()))
            .count();
        ui.horizontal(|ui| {
            let gap = 12.0;
            let w = (ui.available_width() - gap * 2.0) / 3.0;
            stat_card(
                ui,
                w,
                "COLLECTIONS",
                &named.len().to_string(),
                "dossiers Instagram retrouvés",
                TEAL,
            );
            ui.add_space(gap - 8.0);
            // On compte les REELS rangés, pas les appartenances : un réel
            // présent dans deux dossiers ne doit pas être compté deux fois ici,
            // sinon « rangés + sans dossier » dépasse le total de la
            // bibliothèque et les chiffres se contredisent.
            stat_card(
                ui,
                w,
                "RANGÉS",
                &total_tagged.to_string(),
                "réels dans au moins un dossier",
                VIOLET,
            );
            ui.add_space(gap - 8.0);
            stat_card(
                ui,
                w,
                "SANS DOSSIER",
                &untagged.to_string(),
                "enregistrés hors collection",
                AMBER,
            );
        });

        ui.add_space(10.0);
        let full = ui.available_width();
        let mut toggle: Option<String> = None;
        let mut open_reel: Option<u64> = None;
        let mut transcribe: Option<Vec<u64>> = None;
        let mut filter: Option<String> = None;

        if named.is_empty() {
            ScrollArea::vertical()
                .id_salt("collections-scroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    card(ui, full, |ui| {
                        ui.label(
                            RichText::new("Aucune collection retrouvée").size(16.0).color(INK),
                        );
                        ui.label(
                            RichText::new(
                                "Les collections viennent de la récupération Instagram : lancez-la depuis l'écran Transcription pour les rapporter avec leurs dossiers.",
                            )
                            .size(11.0)
                            .color(INK_SOFT),
                        );
                    });
                });
            return;
        }

        ScrollArea::vertical()
            .id_salt("collections-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for (name, count) in &named {
                    let (reels, with_text) = self.store.collection_detail(name);
                    let is_open = self.tool_open.iter().any(|c| c == name);
                    let pct = if *count > 0 { with_text * 100 / *count } else { 0 };
                    card(ui, full, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 2.0;
                                ui.label(RichText::new(name).size(15.5).color(INK));
                                ui.label(
                                    RichText::new(format!(
                                        "{count} réel(s) · {with_text} transcrit(s) · {pct} %"
                                    ))
                                    .size(10.5)
                                    .color(MUTED),
                                );
                            });
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ghost_button(
                                    ui,
                                    if is_open { "Replier" } else { "Ouvrir" },
                                    82.0,
                                )
                                .clicked()
                                {
                                    toggle = Some(name.clone());
                                }
                                // Un bouton par collection : transcrire ce
                                // dossier seul, sans lancer les 37 autres.
                                let restants: Vec<u64> = reels
                                    .iter()
                                    .filter(|r| !r.transcribed() && r.skip.is_empty())
                                    .filter(|r| crate::model::is_reel_url(&r.url))
                                    .map(|r| r.id)
                                    .collect();
                                if !restants.is_empty() {
                                    if ghost_button(
                                        ui,
                                        &format!("Transcrire ({})", restants.len()),
                                        140.0,
                                    )
                                    .clicked()
                                    {
                                        transcribe = Some(restants);
                                    }
                                }
                                if ghost_button(ui, "Filtrer", 74.0).clicked() {
                                    filter = Some(name.clone());
                                }
                            });
                        });

                        if is_open {
                            ui.add_space(8.0);
                            for r in reels.iter().take(60) {
                                ui.horizontal(|ui| {
                                    let mark = if r.transcribed() { "✓" } else { "·" };
                                    let color = if r.transcribed() { GREEN } else { MUTED };
                                    ui.label(RichText::new(mark).size(11.0).color(color));
                                    if link_button(ui, &ellipsis(&r.display_title(), 62)).clicked() {
                                        open_reel = Some(r.id);
                                    }
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(&r.date).size(9.5).color(MUTED),
                                        );
                                    });
                                });
                            }
                            if reels.len() > 60 {
                                ui.label(
                                    RichText::new(format!(
                                        "… et {} autre(s) — utilisez « Filtrer » pour tout voir.",
                                        reels.len() - 60
                                    ))
                                    .size(9.5)
                                    .color(MUTED),
                                );
                            }
                        }
                    });
                    ui.add_space(8.0);
                }

                if untagged > 0 {
                    card(ui, full, |ui| {
                        ui.label(
                            RichText::new(format!("{untagged} réels sans collection"))
                                .size(13.0)
                                .color(INK_SOFT),
                        );
                        ui.label(
                            RichText::new(
                                "Enregistrés sans les ranger dans un dossier. Ils restent visibles dans « Mes reels ».",
                            )
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
                }
                ui.add_space(8.0);
            });

        if let Some(name) = toggle {
            if let Some(pos) = self.tool_open.iter().position(|c| c == &name) {
                self.tool_open.remove(pos);
            } else {
                self.tool_open.push(name);
            }
        }
        if let Some(name) = filter {
            self.collection_filter = Some(name);
            self.theme_filter = None;
            self.page = Page::Reels;
        }
        if let Some(ids) = transcribe {
            let n = ids.len();
            self.transcribe_many(ids, ui.ctx());
            self.toast(format!("Transcription lancée sur {n} réel(s)."));
        }
        if let Some(id) = open_reel {
            self.page = Page::Reels;
            self.selected = Some(id);
            self.open_edit(id);
        }
    }

    // ---------------- outils ----------------

    /// Catalogue des outils cités par les réels, classé par famille.
    ///
    /// C'est la page qui répond à la demande : « rassembler et classer les
    /// outils dont parlent mes réels ». Elle lit les transcriptions déjà
    /// présentes — aucune analyse réseau, tout est local.
    fn tools_page(&mut self, ui: &mut Ui) {
        let catalogue = self.store.tools_catalogue();
        let cited = self
            .store
            .reels
            .iter()
            .filter(|r| r.transcribed() && !r.noisy())
            .count();
        let mut export = false;

        page_header(
            ui,
            "Outils",
            "Les outils dont parlent vos réels, classés par famille.",
            |ui| {
                if ghost_button(ui, "Exporter le catalogue", 176.0).clicked() {
                    export = true;
                }
            },
        );
        ui.add_space(10.0);

        // Bandeau de synthèse : trois chiffres qui disent si la page est utile.
        let cats_used = crate::tools::CATEGORIES
            .iter()
            .filter(|c| catalogue.iter().any(|t| t.hit.category == **c))
            .count();
        let total_citations: usize = catalogue.iter().map(|t| t.hit.reels).sum();
        ui.horizontal(|ui| {
            let gap = 12.0;
            let w = (ui.available_width() - gap * 2.0) / 3.0;
            stat_card(
                ui,
                w,
                "OUTILS REPÉRÉS",
                &catalogue.len().to_string(),
                &format!(
                    "sur {} réels · {} vérifiés à l'image",
                    cited,
                    catalogue.iter().filter(|t| t.hit.confiance.is_some()).count()
                ),
                VIOLET,
            );
            ui.add_space(gap - 8.0);
            stat_card(
                ui,
                w,
                "FAMILLES",
                &cats_used.to_string(),
                "de catégories couvertes",
                TEAL,
            );
            ui.add_space(gap - 8.0);
            stat_card(
                ui,
                w,
                "CITATIONS",
                &total_citations.to_string(),
                "mentions d'un outil connu",
                CORAL,
            );
        });

        ui.add_space(10.0);
        let full = ui.available_width();

        // Filtres par famille : pastilles cliquables, comptées.
        if !catalogue.is_empty() {
            ui.horizontal_wrapped(|ui| {
                if chip(
                    ui,
                    "Toutes",
                    self.tool_filter.is_none() && !self.tool_verifies_only,
                    INK,
                )
                .clicked()
                {
                    self.tool_filter = None;
                    self.tool_verifies_only = false;
                }
                // Compté à part : c'est le seul filtre qui répond à « montre-moi
                // ce qui a été vérifié à l'écran », la question qui a motivé
                // toute la colonne confiance.
                let n_verif = catalogue.iter().filter(|t| t.hit.confiance.is_some()).count();
                if n_verif > 0
                    && chip(
                        ui,
                        &format!("✓ Vérifiés ({n_verif})"),
                        self.tool_verifies_only,
                        GREEN,
                    )
                    .clicked()
                {
                    self.tool_verifies_only = !self.tool_verifies_only;
                }
                for cat in crate::tools::CATEGORIES {
                    let n = catalogue.iter().filter(|t| t.hit.category == *cat).count();
                    if n == 0 {
                        continue;
                    }
                    let selected = self.tool_filter.as_deref() == Some(*cat);
                    if chip(ui, &format!("{cat} ({n})"), selected, VIOLET).clicked() {
                        self.tool_filter = if selected {
                            None
                        } else {
                            Some((*cat).to_string())
                        };
                    }
                }
            });
            ui.add_space(8.0);
        }

        let mut open_reel: Option<u64> = None;
        let mut toggle: Option<String> = None;
        ScrollArea::vertical()
            .id_salt("tools-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if catalogue.is_empty() {
                    card(ui, full, |ui| {
                        ui.label(
                            RichText::new("Aucun outil repéré pour l'instant").size(16.0).color(INK),
                        );
                        ui.label(
                            RichText::new(
                                "Le catalogue se remplit à partir des transcriptions : il faut d'abord que vos réels soient en texte. Commencez par l'écran Transcription.",
                            )
                            .size(11.0)
                            .color(INK_SOFT),
                        );
                    });
                    return;
                }

                // Une carte par famille, dans l'ordre déclaré du catalogue :
                // deux ouvertures de l'écran donnent le même ordre.
                for category in crate::tools::CATEGORIES {
                    if let Some(f) = &self.tool_filter {
                        if f != category {
                            continue;
                        }
                    }
                    let mut rows: Vec<&crate::tools::ToolEntry> = catalogue
                        .iter()
                        .filter(|t| t.hit.category == *category)
                        // Le filtre « vérifiés » restreint les lignes, pas les
                        // familles : une famille dont aucun outil n'est vérifié
                        // disparaît d'elle-même (rows vide).
                        .filter(|t| !self.tool_verifies_only || t.hit.confiance.is_some())
                        .collect();
                    if rows.is_empty() {
                        continue;
                    }
                    rows.sort_by(|a, b| {
                        // Les outils vérifiés à l'image passent devant, quel que
                        // soit leur nombre de citations. Sans ça, un skill cité
                        // une fois se retrouve 12e de sa famille, sous la ligne
                        // de flottaison : l'utilisateur ouvre l'écran, ne voit
                        // que Claude Code et Cursor, et conclut que rien n'a
                        // changé. L'ordre répond à « qu'est-ce qui est attesté »
                        // avant « qu'est-ce qui est populaire ».
                        b.hit
                            .confiance
                            .is_some()
                            .cmp(&a.hit.confiance.is_some())
                            .then(b.hit.reels.cmp(&a.hit.reels))
                            .then(b.hit.stars.unwrap_or(0).cmp(&a.hit.stars.unwrap_or(0)))
                            .then(a.hit.name.cmp(&b.hit.name))
                    });
                    // Sous le filtre « vérifiés », tout est déplié : la liste
                    // tient en une vingtaine de lignes, et la replier
                    // redonnerait exactement le problème qu'on corrige.
                    let is_open =
                        self.tool_verifies_only || self.tool_open.iter().any(|c| c == category);
                    card(ui, full, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(*category).size(15.5).color(INK));
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let count = rows.len();
                                let total: usize = rows.iter().map(|t| t.hit.reels).sum();
                                if ghost_button(
                                    ui,
                                    if is_open { "Replier" } else { "Déplier" },
                                    86.0,
                                )
                                .clicked()
                                {
                                    toggle = Some((*category).to_string());
                                }
                                ui.label(
                                    RichText::new(format!("{count} outils · {total} citations"))
                                        .size(10.0)
                                        .color(MUTED),
                                );
                            });
                        });
                        ui.add_space(6.0);
                        // Fermé : les cinq premiers, pour donner la mesure de
                        // la famille sans noyer la page.
                        let shown = if is_open { rows.len() } else { rows.len().min(5) };
                        for t in rows.iter().take(shown) {
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        RichText::new(&t.hit.name).size(12.5).color(INK),
                                    );
                                    // La fonction, en dessous du nom : sans
                                    // elle, un bloc « Design » ne dit pas ce
                                    // que fait chaque skill qui s'y trouve.
                                    if let Some(f) = t.hit.fonction {
                                        ui.label(
                                            RichText::new(ellipsis(f, 120))
                                                .size(9.5)
                                                .color(MUTED),
                                        );
                                    }
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(
                                        RichText::new(format!("{} réel(s)", t.hit.reels))
                                            .size(10.5)
                                            .color(MUTED),
                                    );
                                    if let Some(s) = t.hit.stars {
                                        let txt = if s >= 1000 {
                                            format!("{:.0} k ★", s as f32 / 1000.0)
                                        } else {
                                            format!("{s} ★")
                                        };
                                        pill_small(ui, &txt, AMBER);
                                    }
                                    // Le verdict visuel : la seule information
                                    // qui distingue « un mot entendu par Whisper »
                                    // de « un nom lu à l'écran ». Sans elle, le
                                    // catalogue fait croire à la même fiabilité
                                    // pour Mole (vérifié) et pour une découverte
                                    // heuristique.
                                    match t.hit.confiance {
                                        Some("haute") => pill_small(ui, "✓ vérifié", GREEN),
                                        Some(_) => pill_small(ui, "✓ probable", TEAL),
                                        None => {}
                                    }
                                });
                            });
                            // Les liens cités, et les réels qui en parlent : un
                            // nom d'outil sans accès au récit ne sert à rien.
                            if is_open {
                                if !t.links.is_empty() {
                                    ui.label(
                                        RichText::new(format!(
                                            "liens cités : {}",
                                            t.links.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                                        ))
                                        .size(9.5)
                                        .color(MUTED),
                                    );
                                }
                                let ids: Vec<u64> = t.reel_ids.iter().take(3).copied().collect();
                                ui.horizontal_wrapped(|ui| {
                                    for id in ids {
                                        if let Some(r) =
                                            self.store.reels.iter().find(|r| r.id == id)
                                        {
                                            if link_button(ui, &ellipsis(&r.display_title(), 42))
                                                .clicked()
                                            {
                                                open_reel = Some(id);
                                            }
                                        }
                                    }
                                });
                            }
                            ui.add_space(4.0);
                        }
                        if !is_open && rows.len() > shown {
                            // Combien de ces lignes cachées sont vérifiées : sans
                            // ce chiffre, une famille repliée ne laisse rien
                            // deviner, et l'utilisateur croit qu'il n'y a rien.
                            let verif_caches = rows
                                .iter()
                                .skip(shown)
                                .filter(|t| t.hit.confiance.is_some())
                                .count();
                            let suite = if verif_caches > 0 {
                                format!(
                                    "… et {} autre(s), dont {} vérifié(s) à l'image — dépliez la famille.",
                                    rows.len() - shown,
                                    verif_caches
                                )
                            } else {
                                format!(
                                    "… et {} autre(s) — dépliez la famille.",
                                    rows.len() - shown
                                )
                            };
                            ui.label(RichText::new(suite).size(10.0).color(MUTED));
                        }
                    });
                    ui.add_space(10.0);
                }

                // Ce que la page ne sait pas faire, dit une fois.
                card(ui, full, |ui| {
                    ui.label(
                        RichText::new("Comment ce catalogue est construit").size(14.0).color(INK),
                    );
                    ui.add_space(3.0);
                    for line in [
                        format!(
                            "Chaque transcription est comparée à une liste fermée de {} outils connus, avec les déformations de la reconnaissance vocale (« base superbe » pour Supabase, « Olama » pour Ollama).",
                            crate::tools::CATALOG_SIZE
                        ),
                        "Un outil absent de cette liste n'est donc pas repéré. La liste s'étend en une ligne de code.".to_string(),
                        "Les étoiles GitHub ne sont affichées que si la phrase qui les contient ne nomme qu'un seul outil : un chiffre attribué au mauvais outil vaut moins que pas de chiffre.".to_string(),
                        "Tout est calculé sur cet ordinateur, à partir des textes déjà transcrits. Aucune requête réseau.".to_string(),
                    ] {
                        bullet_line(ui, &line);
                    }
                });
                ui.add_space(8.0);
            });

        if let Some(cat) = toggle {
            if let Some(pos) = self.tool_open.iter().position(|c| c == &cat) {
                self.tool_open.remove(pos);
            } else {
                self.tool_open.push(cat);
            }
        }
        if let Some(id) = open_reel {
            self.page = Page::Reels;
            self.selected = Some(id);
            self.open_edit(id);
        }
        if export {
            match self.store.save_tools_report() {
                Ok(path) => self.toast(format!("Catalogue écrit : {}", path.display())),
                Err(e) => self.toast(format!("Export impossible : {e}")),
            }
        }
    }

    // ---------------- report ----------------

    fn report_page(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Compte rendu",
            "La veille de la période, condensée et triée par thématique.",
            |_ui| {},
        );
        ui.add_space(12.0);

        let mut export = false;
        let mut copy = false;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Période").size(10.0).color(MUTED));
            for range in [ReportRange::Week, ReportRange::Month, ReportRange::All] {
                if chip(ui, range.label(), self.report_range == range, INK).clicked() {
                    self.report_range = range;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if primary_button(ui, "Exporter en Markdown").clicked() {
                    export = true;
                }
                ui.add_space(4.0);
                if ghost_button(ui, "Copier", 80.0).clicked() {
                    copy = true;
                }
            });
        });
        ui.add_space(12.0);

        let days = self.report_range.days();
        let mut open_theme: Option<String> = None;
        let cutoff = days.map(|d| date_str(now_epoch() - d * DAY));
        let mut filtered: Vec<Reel> = self
            .store
            .reels
            .iter()
            .filter(|r| cutoff.as_ref().map(|c| r.date.as_str() >= c.as_str()).unwrap_or(true))
            .cloned()
            .collect();
        filtered.sort_by(|a, b| b.epoch().cmp(&a.epoch()));

        // Le compte rendu ne présente que ce qui a un contenu lisible et une
        // thématique défendable. Avant, « À classer » regroupait 1 528 reels et
        // noyait les vraies thématiques : la page devenait une liste
        // interminable au lieu d'une synthèse. Ce qui n'est pas encore prêt est
        // résumé en une ligne à la fin, avec le chemin pour le traiter.
        let _transcribed = filtered.iter().filter(|r| r.transcribed()).count();
        let pending = filtered
            .iter()
            .filter(|r| !r.transcribed())
            .count();
        let ambiguous = filtered
            .iter()
            .filter(|r| r.transcribed() && !r.noisy() && r.theme == "À classer")
            .count();
        let noise = filtered.iter().filter(|r| r.noisy()).count();

        let mut groups: BTreeMap<String, Vec<Reel>> = BTreeMap::new();
        for r in filtered.iter().filter(|r| r.transcribed() && !r.noisy() && r.theme != "À classer") {
            groups.entry(r.theme.clone()).or_default().push(r.clone());
        }
        let mut group_list: Vec<(String, Vec<Reel>)> = groups.into_iter().collect();
        group_list.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.0.cmp(&b.0)));
        let top = group_list.first().map(|(n, l)| (n.clone(), l.len()));
        let digestible = group_list.iter().map(|(_, l)| l.len()).sum::<usize>();

        ScrollArea::vertical()
            .id_salt("report-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let intro = if filtered.is_empty() {
                    "Aucun reel sur cette période. Ajoutez un reel ou élargissez la période pour voir apparaître votre compte rendu.".to_string()
                } else if digestible == 0 {
                    format!(
                        "Sur cette période, {} reels ont été rassemblés, mais aucun n'a encore de texte exploitable : il n'y a donc rien à résumer. Le détail de ce qui manque est plus bas.",
                        filtered.len()
                    )
                } else {
                    format!(
                        "Sur cette période, {} reels ont été rassemblés. {} ont un texte exploitable et sont triés ci-dessous en {} thématiques.{}{}",
                        filtered.len(),
                        digestible,
                        group_list.len(),
                        top.map(|(name, count)| format!(
                            " La thématique la plus active est {name}, avec {count} reel(s)."
                        ))
                        .unwrap_or_default(),
                        if pending + ambiguous + noise > 0 {
                            format!(
                            " {} reels ne sont pas encore exploitables (voir le détail en bas de page).",
                                pending + ambiguous + noise
                            )
                        } else {
                            String::new()
                        }
                    )
                };
                Frame::new()
                    .fill(CARD)
                    .stroke(Stroke::new(1.0, BORDER))
                    .corner_radius(16)
                    .inner_margin(20)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("SYNTHÈSE DE LA PÉRIODE")
                                    .size(9.0)
                                    .color(CORAL)
                                    .extra_letter_spacing(1.2),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!(
                                        "{} · {}",
                                        french_date_long(now_epoch()),
                                        self.report_range.label()
                                    ))
                                    .size(10.5)
                                    .color(MUTED),
                                );
                            });
                        });
                        ui.add_space(6.0);
                        ui.label(RichText::new(intro).size(14.0).color(INK));
                    });

                ui.add_space(14.0);
                if group_list.is_empty() {
                    card(ui, ui.available_width(), |ui| {
                        ui.set_min_height(160.0);
                        empty_hint(ui, "Rien à afficher pour cette période.");
                    });
                }
                for (name, list) in &group_list {
                    let color = theme_color(name);
                    card(ui, ui.available_width(), |ui| {
                        ui.horizontal(|ui| {
                            let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 22.0), Sense::hover());
                            ui.painter().circle_filled(rect.center(), 5.0, color);
                            ui.label(RichText::new(name).size(16.0).color(INK));
                            ui.label(
                                RichText::new(format!("{} reel(s)", list.len()))
                                    .size(11.0)
                                    .color(MUTED),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let first = list.iter().map(|r| r.epoch()).min().unwrap_or(0);
                                let last = list.iter().map(|r| r.epoch()).max().unwrap_or(0);
                                ui.label(
                                    RichText::new(format!(
                                        "{} → {}",
                                        french_date_short(first),
                                        french_date_short(last)
                                    ))
                                    .size(10.0)
                                    .color(MUTED),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        for (i, r) in list.iter().take(THEME_PAGE_SIZE).enumerate() {
                            if i > 0 {
                                ui.add_space(6.0);
                                ui.separator();
                                ui.add_space(6.0);
                            }
                            ui.horizontal_top(|ui| {
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 3.0;
                                    ui.horizontal(|ui| {
                                        ui.label(RichText::new(r.display_title()).size(13.0).color(INK));
                                        if r.transcribed() {
                                            pill_small(ui, "transcrit", GREEN);
                                        } else {
                                            pill_small(ui, "à transcrire", AMBER);
                                        }
                                    });
                                    ui.label(
                                        RichText::new(format!(
                                            "{} · {} · {}",
                                            if r.author.is_empty() { "Auteur inconnu" } else { &r.author },
                                            french_date_short(r.epoch()),
                                            if r.seconds > 0 {
                                                format!("{} s", r.seconds)
                                            } else {
                                                "durée inconnue".to_string()
                                            }
                                        ))
                                        .size(10.0)
                                        .color(MUTED),
                                    );
                                    if r.transcribed() {
                                        ui.label(
                                            RichText::new(&r.summary)
                                                .size(11.5)
                                                .color(INK_SOFT),
                                        );
                                    }
                                });
                            });
                        }
                        // Une thématique peut contenir des dizaines de reels :
                        // les lister tous rendait la page illisible. On annonce
                        // le reste et on renvoie vers la bibliothèque filtrée.
                        if list.len() > THEME_PAGE_SIZE {
                            ui.add_space(8.0);
                            if link_button(
                                ui,
                                &format!(
                                    "Voir les {} autres reels de cette thématique →",
                                    list.len() - THEME_PAGE_SIZE
                                ),
                            )
                            .clicked()
                            {
                                open_theme = Some(name.clone());
                            }
                        }
                    });
                    ui.add_space(10.0);
                }

                // Ce qui n'a pas pu entrer dans la synthèse, dit franchement.
                if !filtered.is_empty() {
                    card(ui, ui.available_width(), |ui| {
                        section_header(ui, "Ce qui reste à traiter", Some("sur cette période"));
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(
                                "Ces reels ne sont pas encore résumables. Le compte rendu les ignore pour rester lisible, mais ils restent dans la bibliothèque.",
                            )
                            .size(10.5)
                            .color(MUTED),
                        );
                        ui.add_space(6.0);
                        for (label, n, color) in [
                            ("sans transcription (texte absent)", pending, AMBER),
                            ("texte lisible mais thématique indécise", ambiguous, BLUE),
                            ("texte sans information (musique, sous-titres)", noise, MUTED),
                        ] {
                            if n == 0 {
                                continue;
                            }
                            ui.horizontal(|ui| {
                                let (rect, _) =
                                    ui.allocate_exact_size(Vec2::new(9.0, 9.0), Sense::hover());
                                ui.painter().circle_filled(rect.center(), 4.0, color);
                                ui.label(
                                    RichText::new(format!("{n} reel(s) {label}"))
                                        .size(11.0)
                                        .color(INK_SOFT),
                                );
                            });
                        }
                        ui.add_space(8.0);
                        if ghost_button(ui, "Ouvrir la bibliothèque filtrée", 240.0).clicked() {
                            open_theme = Some(String::new());
                        }
                    });
                }
                ui.add_space(4.0);
            });

        if export {
            match self.store.save_report(days) {
                Ok(path) => self.toast(format!(
                    "Compte rendu exporté : {}",
                    path.display()
                )),
                Err(e) => self.toast(format!("Export impossible : {e}")),
            }
        }
        if copy {
            ui.ctx().copy_text(self.store.report_markdown(days));
            self.toast("Compte rendu copié.");
        }
        if let Some(theme) = open_theme {
            self.page = Page::Reels;
            self.theme_filter = if theme.is_empty() { None } else { Some(theme) };
            self.status_filter = StatusFilter::All;
            self.query.clear();
        }
    }

    // ---------------- settings ----------------

    fn settings_page(&mut self, ui: &mut Ui) {
        page_header(
            ui,
            "Réglages",
            "L'actualisation, la boîte de dépôt et vos données.",
            |_ui| {},
        );
        ui.add_space(12.0);

        // Ce que l'outil ne fait pas, dit une fois, clairement. Sans cette
        // phrase, la page laissait croire à une connexion à Instagram : rien
        // n'est demandé, rien n'est envoyé, et l'export des favoris reste la
        // seule voie officielle pour récupérer la liste des reels enregistrés.
        Frame::new()
            .fill(tint(BLUE))
            .stroke(Stroke::new(1.0, BLUE.gamma_multiply(0.30)))
            .corner_radius(12)
            .inner_margin(Margin::symmetric(16, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Ce que ReelScope ne fait pas")
                        .size(11.5)
                        .color(BLUE)
                        .strong(),
                );
                ui.add_space(2.0);
                ui.label(
                    RichText::new(
                        "L'application ne se connecte jamais à Instagram et ne demande aucun identifiant : elle ne voit donc pas vos favoris. Les liens viennent de l'export officiel « Enregistré », ou d'un collage manuel. Tout le reste — transcription, résumé, classement, comptes rendus — se fait sur cet ordinateur.",
                    )
                    .size(11.0)
                    .color(INK_SOFT),
                );
            });
        ui.add_space(12.0);

        ScrollArea::vertical()
            .id_salt("settings-scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let full = ui.available_width();
                let col = ((full - 14.0) / 2.0).floor();

                // --- Bureau et actualisation automatique -----------------
                card(ui, full, |ui| {
                    ui.label(
                        RichText::new("Lancer l'application depuis le Bureau")
                            .size(15.0)
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(
                            "Crée une icône « ReelScope » sur le Bureau : un double-clic ouvre l'application, moteur de transcription inclus.",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(8.0);
                    let exists = crate::desktop::desktop_dir()
                        .join("ReelScope.app")
                        .is_dir();
                    ui.horizontal(|ui| {
                        let label = if exists {
                            "Mettre à jour l'icône"
                        } else {
                            "Installer l'icône sur le Bureau"
                        };
                        if primary_button(ui, label).clicked() {
                            match crate::desktop::install_desktop_app() {
                                Ok(p) => self.toast(format!(
                                    "Icône installée : {}",
                                    p.parent()
                                        .map(|d| d.display().to_string())
                                        .unwrap_or_else(|| p.display().to_string())
                                )),
                                Err(e) => self.toast(format!("Installation impossible : {e}")),
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(if exists {
                                    "Icône présente sur le Bureau"
                                } else {
                                    "Pas encore installée"
                                })
                                .size(10.5)
                                .color(if exists { GREEN } else { INK_SOFT }),
                            );
                        });
                    });
                });

                ui.add_space(14.0);
                card(ui, full, |ui| {
                    ui.label(
                        RichText::new("Actualisation automatique chaque jour")
                            .size(15.0)
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(
                            "Une tâche système ouvre la veille une fois par jour, même si l'application est fermée : elle scanne la boîte de dépôt, transcrit ce qui attend et écrit le compte rendu. Aucune fenêtre ne s'ouvre.",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(8.0);
                    let installed = crate::desktop::daily_schedule_installed();
                    ui.horizontal(|ui| {
                        if installed {
                            if ghost_button(ui, "Désactiver", 120.0).clicked() {
                                match crate::desktop::remove_daily_schedule() {
                                    Ok(_) => self.toast("Actualisation automatique désactivée."),
                                    Err(e) => self.toast(format!("Impossible : {e}")),
                                }
                            }
                        } else if primary_button(ui, "Activer l'actualisation de 8 h").clicked() {
                            match crate::desktop::install_daily_schedule(8, 30) {
                                Ok(_) => self.toast(
                                    "Actualisation activée : tous les jours à 8 h 30.",
                                ),
                                Err(e) => self.toast(format!("Impossible : {e}")),
                            }
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(if installed {
                                    "Active · tous les jours à 8 h 30"
                                } else {
                                    "Inactive"
                                })
                                .size(10.5)
                                .color(if installed { GREEN } else { INK_SOFT }),
                            );
                        });
                    });
                });

                ui.add_space(14.0);
                ui.horizontal_top(|ui| {
                    card(ui, col, |ui| {
                        ui.set_min_height(168.0);
                        ui.label(
                            RichText::new("Lecture de la boîte de dépôt")
                                .size(15.0)
                                .color(INK),
                        );
                        ui.label(
                            RichText::new(
                                "Chaque ouverture de l'application vérifie la boîte de dépôt : les nouvelles vidéos y sont enregistrées automatiquement. C'est indépendant de la tâche quotidienne ci-dessus, qui, elle, tourne même application fermée.",
                            )
                            .size(11.5)
                            .color(INK_SOFT),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(format!(
                                "Dernière : {}  ·  Prochaine : {}",
                                relative(self.store.last_sync),
                                until_next_sync(self.store.last_sync)
                            ))
                            .size(11.0)
                            .color(MUTED),
                        );
                        ui.add_space(10.0);
                        if primary_button(ui, "Actualiser maintenant").clicked() {
                            let n = self.store.sync();
                            self.toast(if n > 0 {
                                format!("{n} nouveau(x) reel(s) importé(s).")
                            } else {
                                "Aucun nouveau fichier dans la boîte de dépôt.".to_string()
                            });
                        }
                    });
                    ui.add_space(6.0);
                    card(ui, col, |ui| {
                        ui.set_min_height(168.0);
                        ui.label(RichText::new("Boîte de dépôt").size(15.0).color(INK));
                        ui.label(
                            RichText::new(
                                "Déposez une vidéo ou un fichier .txt / .md par reel : il est pris en compte à la prochaine actualisation. Les vidéos attendent ensuite la transcription (écran Transcription).",
                            )
                            .size(11.5)
                            .color(INK_SOFT),
                        );
                        ui.add_space(6.0);
                        Frame::new()
                            .fill(BG_SOFT)
                            .corner_radius(8)
                            .inner_margin(9)
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(ellipsis(&self.store.inbox.to_string_lossy(), 52))
                                        .size(10.0)
                                        .color(INK_SOFT),
                                );
                            });
                        ui.add_space(8.0);
                        if ghost_button(ui, "Ouvrir le dossier", 150.0).clicked() {
                            let _ = std::fs::create_dir_all(&self.store.inbox);
                            open_external(&self.store.inbox.to_string_lossy());
                        }
                    });
                });

                ui.add_space(14.0);
                card(ui, full, |ui| {
                    ui.label(
                        RichText::new("Importer mes réels enregistrés (favoris)")
                            .size(15.0)
                            .color(INK),
                    );
                    ui.label(
                        RichText::new(
                            "Dans Instagram : Accounts Center → Vos informations et permissions → Exporter vos informations. Cochez seulement « Enregistré », choisissez le format JSON et « Depuis le début ».",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(tint(BLUE))
                        .corner_radius(10)
                        .inner_margin(12)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(
                                        RichText::new("Glissez saved_posts.json sur la fenêtre")
                                            .size(12.0)
                                            .color(INK),
                                    );
                                    ui.label(
                                        RichText::new("ou choisissez le fichier :")
                                            .size(10.5)
                                            .color(MUTED),
                                    );
                                });
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ghost_button(ui, "Choisir le fichier", 138.0).clicked() {
                                        if let Some(path) = pick_json_file() {
                                            match self.store.import_instagram_export(&path) {
                                                Ok(n) => self.toast(format!(
                                                    "{n} reel(s) enregistré(s) importé(s). Ajoutez leur transcription."
                                                )),
                                                Err(e) => self.toast(format!("Import impossible : {e}")),
                                            }
                                        }
                                    }
                                });
                            });
                        });
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "L'export contient le lien, le compte et la date d'enregistrement. Il ne contient ni légende ni audio : le texte dit reste à coller.",
                        )
                        .size(10.5)
                        .color(MUTED),
                    );
                });

                ui.add_space(14.0);
                card(ui, full, |ui| {
                    ui.label(RichText::new("Instagram, vidéos et transcription").size(15.0).color(INK));
                    ui.label(
                        RichText::new(
                            "Voici exactement ce que ReelScope fait, et ce qu'il ne fait pas.",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(10.0);
                    status_row(
                        ui,
                        "Compte Instagram",
                        "Non connecté. Aucun identifiant n'est demandé : la connexion au compte n'est pas disponible.",
                        AMBER,
                    );
                    status_row(
                        ui,
                        "Réels enregistrés (favoris)",
                        "Pas de connexion directe. L'import ci-dessous récupère la liste des liens depuis l'export officiel, sans vidéo ni texte.",
                        AMBER,
                    );
                    status_row(
                        ui,
                        "Son des vidéos",
                        "Écouté, oui : la piste sonore des vidéos déposées est transcrite par un moteur qui tourne sur cet ordinateur.",
                        GREEN,
                    );
                    status_row(
                        ui,
                        "Vidéo → texte",
                        "Automatique. Déposez une vidéo : le texte sort en une à trois minutes selon sa durée, puis le résumé, les points clés et les mots-clés se calculent.",
                        GREEN,
                    );
                    status_row(
                        ui,
                        "Traduction",
                        "Non. Le compte rendu reste dans la langue du texte que vous fournissez.",
                        AMBER,
                    );
                    status_row(
                        ui,
                        "Import quotidien",
                        "Oui, mais uniquement depuis la boîte de dépôt de cet ordinateur (.txt ou .md).",
                        GREEN,
                    );
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new(
                            "Pourquoi cette limite ? Instagram ne fournit pas d'accès direct à une application de bureau, et ReelScope reste volontairement hors ligne : vos textes ne quittent pas votre ordinateur.",
                        )
                        .size(10.5)
                        .color(MUTED),
                    );
                });

                ui.add_space(14.0);
                card(ui, full, |ui| {
                    ui.label(RichText::new("Format d'une note").size(15.0).color(INK));
                    ui.label(
                        RichText::new(
                            "Les premières lignes sont facultatives. Le texte après les trois tirets devient la transcription.",
                        )
                        .size(11.5)
                        .color(INK_SOFT),
                    );
                    ui.add_space(8.0);
                    Frame::new()
                        .fill(Color32::from_rgb(28, 26, 33))
                        .corner_radius(10)
                        .inner_margin(14)
                        .show(ui, |ui| {
                            ui.set_min_width(ui.available_width());
                            ui.label(
                                RichText::new(
                                    "Titre: 3 routines pour mieux dormir\nAuteur: @mon.compte\nTheme: Sommeil\nDuree: 48\nLien: https://www.instagram.com/reel/...\n---\nLe texte dit dans la vidéo, collé ici…",
                                )
                                .monospace()
                                .size(11.0)
                                .color(Color32::from_rgb(228, 222, 232)),
                            );
                        });
                });

                ui.add_space(14.0);
                ui.horizontal_top(|ui| {
                    card(ui, col, |ui| {
                        ui.set_min_height(178.0);
                        ui.label(RichText::new("Vos données").size(15.0).color(INK));
                        ui.label(
                            RichText::new(format!(
                                "{} reels · {} transcrits · {} thématiques",
                                self.store.reels.len(),
                                self.store.transcribed_count(),
                                self.store.themes().len()
                            ))
                            .size(11.5)
                            .color(INK_SOFT),
                        );
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(format!(
                                "Fichier : {}",
                                ellipsis(&self.store.data_path.to_string_lossy(), 48)
                            ))
                            .size(10.0)
                            .color(MUTED),
                        );
                        ui.add_space(10.0);
                        if ghost_button(ui, "Réinitialiser les exemples", 180.0).clicked() {
                            self.store.reset_demo();
                            self.toast("Les reels d'exemple ont été rechargés.");
                        }
                        ui.add_space(4.0);
                        if danger_button(ui, "Supprimer les exemples", 180.0).clicked() {
                            self.confirm_demo = true;
                        }
                        if !self.store.reels.iter().any(|r| r.demo) {
                            ui.label(
                                RichText::new("Aucun exemple restant.")
                                    .size(10.0)
                                    .color(MUTED),
                            );
                        }
                    });
                    ui.add_space(6.0);
                    card(ui, col, |ui| {
                        ui.set_min_height(178.0);
                        ui.label(RichText::new("Repartir de zéro").size(15.0).color(INK));
                        ui.label(
                            RichText::new(
                                "Efface tous les reels, les résumés et l'historique d'actualisation sur cet ordinateur. Cette action est définitive.",
                            )
                            .size(11.5)
                            .color(INK_SOFT),
                        );
                        ui.add_space(12.0);
                        if danger_button(ui, "Tout effacer", 130.0).clicked() {
                            self.confirm_clear = true;
                        }
                        ui.add_space(10.0);
                        ui.label(
                            RichText::new(
                                "Version locale : aucune connexion à Instagram n'est effectuée.",
                            )
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
                });

                ui.add_space(14.0);
                card(ui, full, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.label(RichText::new("Comment ajouter vos reels").size(15.0).color(INK));
                            ui.add_space(3.0);
                            for (i, step) in [
                                "Copiez le lien du reel et le texte de ses sous-titres (ou sa transcription).",
                                "Cliquez sur « Ajouter un reel », collez les deux, choisissez un thème.",
                                "Le résumé, les points clés et les mots-clés se calculent automatiquement.",
                                "Retrouvez le compte rendu par thème et exportez-le quand vous voulez.",
                            ]
                            .iter()
                            .enumerate()
                            {
                                ui.horizontal_top(|ui| {
                                    let (rect, _) = ui.allocate_exact_size(Vec2::new(20.0, 20.0), Sense::hover());
                                    ui.painter().circle_filled(rect.center(), 9.0, tint(CORAL));
                                    ui.painter().text(
                                        rect.center(),
                                        Align2::CENTER_CENTER,
                                        (i + 1).to_string(),
                                        FontId::proportional(10.0),
                                        CORAL,
                                    );
                                    ui.label(RichText::new(*step).size(11.5).color(INK_SOFT));
                                });
                            }
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, "+  Ajouter un reel").clicked() {
                                self.open_new();
                            }
                        });
                    });
                });
                ui.add_space(8.0);
            });
    }

    // ---------------- modals & toast ----------------

    fn modals(&mut self, ctx: &egui::Context) {
        if self.editor.is_some() {
            let mut draft = self.editor.take().unwrap();
            let themes = self.store.theme_names();
            let mut save = false;
            let mut cancel = false;
            let resp = Modal::new(Id::unique("editor-modal"))
                .frame(
                    Frame::new()
                        .fill(CARD)
                        .stroke(Stroke::new(1.0, BORDER))
                        .corner_radius(18)
                        .inner_margin(24),
                )
                .show(ctx, |ui| {
                    ui.set_width(620.0);
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(if draft.id.is_some() {
                                    "Modifier le reel"
                                } else {
                                    "Ajouter un reel"
                                })
                                .size(20.0)
                                .color(INK),
                            );
                            ui.label(
                                RichText::new(
                                    "Le résumé et les mots-clés sont calculés à partir de la transcription.",
                                )
                                .size(11.0)
                                .color(MUTED),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("×").size(20.0).color(MUTED))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                )
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                cancel = true;
                            }
                        });
                    });
                    ui.add_space(14.0);

                    field_label(ui, "Titre du reel");
                    ui.add(
                        egui::TextEdit::singleline(&mut draft.title)
                            .hint_text("Ex. Trois astuces pour mieux dormir")
                            .desired_width(f32::INFINITY)
                            .margin(Margin::symmetric(11, 8)),
                    );
                    ui.add_space(8.0);

                    ui.horizontal_top(|ui| {
                        let w = (ui.available_width() - 12.0) / 2.0;
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                field_label(ui, "Auteur / compte");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.author)
                                        .hint_text("@compte")
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(11, 8)),
                                );
                            },
                        );
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                field_label(ui, "Thématique");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.theme)
                                        .hint_text("Ex. Sommeil")
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(11, 8)),
                                );
                            },
                        );
                    });
                    if !themes.is_empty() {
                        ui.horizontal_wrapped(|ui| {
                            for t in themes.iter().take(6) {
                                if chip(ui, t, draft.theme == *t, theme_color(t)).clicked() {
                                    draft.theme = t.clone();
                                }
                            }
                        });
                    }
                    ui.add_space(6.0);

                    ui.horizontal_top(|ui| {
                        let w = (ui.available_width() - 24.0) / 3.0;
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                field_label(ui, "Lien du reel");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.url)
                                        .hint_text("https://…")
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(11, 8)),
                                );
                            },
                        );
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                field_label(ui, "Date (AAAA-MM-JJ)");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.date)
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(11, 8)),
                                );
                            },
                        );
                        ui.add_space(6.0);
                        ui.allocate_ui_with_layout(
                            Vec2::new(w, 0.0),
                            Layout::top_down(Align::Min),
                            |ui| {
                                ui.set_width(w);
                                field_label(ui, "Durée (secondes)");
                                ui.add(
                                    egui::TextEdit::singleline(&mut draft.seconds)
                                        .hint_text("48")
                                        .desired_width(f32::INFINITY)
                                        .margin(Margin::symmetric(11, 8)),
                                );
                            },
                        );
                    });
                    ui.add_space(10.0);
                    field_label(ui, "Transcription");
                    ui.add(
                        egui::TextEdit::multiline(&mut draft.transcript)
                            .hint_text(
                                "Collez ici le texte dit dans la vidéo, ou les sous-titres automatiques…",
                            )
                            .desired_rows(8)
                            .desired_width(f32::INFINITY)
                            .margin(Margin::symmetric(11, 8)),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "{} mots · résumé automatique",
                                word_count(&draft.transcript)
                            ))
                            .size(10.0)
                            .color(MUTED),
                        );
                    });
                    if let Some(err) = &draft.error {
                        ui.add_space(4.0);
                        ui.label(RichText::new(err).size(11.0).color(CORAL));
                    }
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        if ghost_button(ui, "Annuler", 92.0).clicked() {
                            cancel = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if primary_button(ui, "Enregistrer et condenser").clicked() {
                                save = true;
                            }
                        });
                    });
                });
            if cancel || resp.backdrop_response.clicked() {
                return;
            }
            if save {
                self.save_draft(draft);
            } else {
                self.editor = Some(draft);
            }
        }

        if let Some(id) = self.confirm_delete {
            let title = self
                .store
                .reels
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.title.clone())
                .unwrap_or_default();
            let (yes, no) = confirm_dialog(
                ctx,
                "delete-reel",
                "Supprimer ce reel ?",
                &format!("« {title} » sera retiré de votre veille avec son résumé."),
                "Supprimer",
            );
            if yes {
                self.store.delete(id);
                if self.selected == Some(id) {
                    self.selected = None;
                }
                self.confirm_delete = None;
                self.toast("Reel supprimé.");
            } else if no {
                self.confirm_delete = None;
            }
        }

        if self.confirm_clear {
            let (yes, no) = confirm_dialog(
                ctx,
                "clear-all",
                "Tout effacer ?",
                "Tous vos reels, résumés et historiques seront supprimés définitivement.",
                "Tout effacer",
            );
            if yes {
                self.store.clear_all();
                self.selected = None;
                self.confirm_clear = false;
                self.toast("Toutes les données ont été effacées.");
            } else if no {
                self.confirm_clear = false;
            }
        }

        if self.confirm_demo {
            let (yes, no) = confirm_dialog(
                ctx,
                "delete-demo",
                "Supprimer les exemples ?",
                "Seuls les reels d'exemple seront retirés. Vos propres reels restent intacts.",
                "Supprimer les exemples",
            );
            if yes {
                self.store.delete_demo();
                self.selected = None;
                self.confirm_demo = false;
                self.toast("Les exemples ont été supprimés.");
            } else if no {
                self.confirm_demo = false;
            }
        }
    }

    fn toast_overlay(&self, ctx: &egui::Context) {
        let Some((msg, _)) = &self.toast else {
            return;
        };
        egui::Area::new(Id::unique("toast"))
            .anchor(Align2::RIGHT_BOTTOM, Vec2::new(-24.0, -22.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(Color32::from_rgb(30, 27, 36))
                    .corner_radius(12)
                    .inner_margin(Margin::symmetric(16, 11))
                    .show(ui, |ui| {
                        ui.set_max_width(420.0);
                        ui.label(RichText::new(msg).size(12.0).color(Color32::WHITE));
                    });
            });
    }
}

// ---------------- shared widgets ----------------

/// Cadre en pointillés : quatre côtés tracés par segments réguliers. Sert de
/// repère « déposez ici », là où un cadre plein ressemblerait à une carte.
fn dashed_rect(p: &egui::Painter, rect: Rect, radius: f32, color: Color32) {
    let _ = radius;
    let dash = 6.0;
    let gap = 4.0;
    let stroke = Stroke::new(1.2, color);
    let mut x = rect.left();
    while x < rect.right() {
        let end = (x + dash).min(rect.right());
        p.line_segment([Pos2::new(x, rect.top()), Pos2::new(end, rect.top())], stroke);
        p.line_segment(
            [Pos2::new(x, rect.bottom()), Pos2::new(end, rect.bottom())],
            stroke,
        );
        x += dash + gap;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        let end = (y + dash).min(rect.bottom());
        p.line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.left(), end)], stroke);
        p.line_segment(
            [Pos2::new(rect.right(), y), Pos2::new(rect.right(), end)],
            stroke,
        );
        y += dash + gap;
    }
}

fn page_header(ui: &mut Ui, title: &str, subtitle: &str, right: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new(title).size(25.0).color(INK));
            ui.label(RichText::new(subtitle).size(11.5).color(MUTED));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            right(ui);
            ui.add_space(6.0);
            ui.label(
                RichText::new(french_date_long(now_epoch()))
                    .size(10.5)
                    .color(MUTED),
            );
        });
    });
}

fn card(ui: &mut Ui, width: f32, add: impl FnOnce(&mut Ui)) {
    let inner = (width - 38.0).max(80.0);
    Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(16)
        .inner_margin(18)
        .show(ui, |ui| {
            ui.set_width(inner);
            ui.vertical(|ui| {
                ui.set_width(inner);
                add(ui);
            });
        });
}

fn section_header(ui: &mut Ui, title: &str, right: Option<&str>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(14.5).color(INK));
        if let Some(r) = right {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(r).size(10.0).color(MUTED));
            });
        }
    });
}

fn stat_card(ui: &mut Ui, w: f32, label: &str, value: &str, sub: &str, accent: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 88.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 15, CARD);
    p.rect_stroke(rect, 15, Stroke::new(1.0, BORDER), StrokeKind::Inside);
    p.circle_filled(Pos2::new(rect.right() - 20.0, rect.top() + 20.0), 4.0, accent);
    p.text(
        Pos2::new(rect.left() + 17.0, rect.top() + 16.0),
        Align2::LEFT_TOP,
        label,
        FontId::proportional(9.0),
        MUTED,
    );
    p.text(
        Pos2::new(rect.left() + 17.0, rect.top() + 33.0),
        Align2::LEFT_TOP,
        value,
        FontId::proportional(if value.chars().count() > 6 { 19.0 } else { 26.0 }),
        INK,
    );
    p.text(
        Pos2::new(rect.left() + 17.0, rect.bottom() - 15.0),
        Align2::LEFT_BOTTOM,
        ellipsis(sub, (w / 6.2) as usize),
        FontId::proportional(10.0),
        MUTED,
    );
}

fn pill(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(tint(color))
        .corner_radius(20)
        .inner_margin(Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(10.0).color(color));
        });
}

fn pill_small(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(tint(color))
        .corner_radius(20)
        .inner_margin(Margin::symmetric(7, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(8.5).color(color));
        });
}

fn chip(ui: &mut Ui, label: &str, selected: bool, color: Color32) -> Response {
    let text = RichText::new(label)
        .size(10.5)
        .color(if selected { Color32::WHITE } else { INK_SOFT });
    let btn = egui::Button::new(text)
        .fill(if selected { color } else { CARD })
        .stroke(if selected {
            Stroke::NONE
        } else {
            Stroke::new(1.0, BORDER)
        })
        .corner_radius(20)
        .min_size(Vec2::new(0.0, 27.0));
    ui.add(btn).on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn primary_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.5).color(Color32::WHITE))
            .fill(CORAL)
            .stroke(Stroke::NONE)
            .corner_radius(10)
            .min_size(Vec2::new(0.0, 34.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn ghost_button(ui: &mut Ui, label: &str, w: f32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(INK))
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(9)
            .min_size(Vec2::new(w, 32.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn danger_button(ui: &mut Ui, label: &str, w: f32) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(11.0).color(CORAL))
            .fill(tint(CORAL))
            .stroke(Stroke::new(1.0, tint(CORAL)))
            .corner_radius(9)
            .min_size(Vec2::new(w, 30.0)),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn link_button(ui: &mut Ui, label: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(label).size(10.5).color(CORAL))
            .fill(Color32::TRANSPARENT)
            .stroke(Stroke::NONE),
    )
    .on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn bullet_line(ui: &mut Ui, text: &str) {
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(10.0, 18.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 2.5, CORAL);
        ui.add(
            egui::Label::new(RichText::new(text).size(11.5).color(INK_SOFT))
                .selectable(false)
                .wrap(),
        );
    });
}

fn field_label(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(10.0).color(MUTED));
    ui.add_space(1.0);
}

fn empty_hint(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(11.5).color(MUTED));
}

fn status_row(ui: &mut Ui, label: &str, answer: &str, color: Color32) {
    ui.horizontal_top(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::new(12.0, 18.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 3.5, color);
        ui.allocate_ui_with_layout(
            Vec2::new(180.0, 0.0),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(180.0);
                ui.label(RichText::new(label).size(11.5).color(INK));
            },
        );
        ui.add_space(4.0);
        ui.add(
            egui::Label::new(RichText::new(answer).size(11.5).color(INK_SOFT)).wrap(),
        );
    });
    ui.add_space(3.0);
}

#[derive(Clone, Copy)]
enum NavIcon {
    Grid,
    Play,
    Wave,
    Doc,
    Sliders,
    /// Une étiquette : le catalogue d'outils.
    Tag,
    /// Un dossier : les collections Instagram.
    Folder,
}

fn nav_item(
    ui: &mut Ui,
    page: &mut Page,
    target: Page,
    label: &str,
    icon: NavIcon,
    badge: Option<usize>,
) {
    let (rect, resp) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.0), Sense::click());
    let active = *page == target;
    if active {
        ui.painter().rect_filled(rect, 10, SIDEBAR_CARD);
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(rect.left(), rect.center().y - 9.0),
                Vec2::new(3.0, 18.0),
            ),
            2,
            CORAL,
        );
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 10, SIDEBAR_HOVER);
    }
    let color = if active { SIDEBAR_TEXT } else { SIDEBAR_MUTED };
    paint_icon(
        ui.painter(),
        Rect::from_center_size(
            Pos2::new(rect.left() + 21.0, rect.center().y),
            Vec2::new(15.0, 15.0),
        ),
        icon,
        color,
    );
    ui.painter().text(
        Pos2::new(rect.left() + 38.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(12.5),
        color,
    );
    if let Some(n) = badge {
        ui.painter().text(
            Pos2::new(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            n.to_string(),
            FontId::proportional(9.5),
            SIDEBAR_MUTED,
        );
    }
    if resp.clicked() {
        *page = target;
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand);
}

fn paint_icon(p: &egui::Painter, r: Rect, icon: NavIcon, c: Color32) {
    let stroke = Stroke::new(1.5, c);
    match icon {
        NavIcon::Grid => {
            let s = r.width() * 0.40;
            for (dx, dy) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
                let min = Pos2::new(
                    r.left() + dx * (s + 2.0),
                    r.top() + dy * (s + 2.0),
                );
                p.rect_stroke(
                    Rect::from_min_size(min, Vec2::splat(s)),
                    2,
                    stroke,
                    StrokeKind::Inside,
                );
            }
        }
        NavIcon::Play => {
            p.rect_stroke(r, 3, stroke, StrokeKind::Inside);
            let c0 = r.center();
            p.add(egui::Shape::convex_polygon(
                vec![
                    Pos2::new(c0.x - 2.5, c0.y - 4.0),
                    Pos2::new(c0.x + 4.0, c0.y),
                    Pos2::new(c0.x - 2.5, c0.y + 4.0),
                ],
                c,
                Stroke::NONE,
            ));
        }
        NavIcon::Wave => {
            // Forme d'onde simple : cinq barres de hauteurs différentes,
            // reconnaissable comme « audio » sans dépendre d'une icône.
            let heights = [0.35f32, 0.85, 1.0, 0.6, 0.3];
            for (i, h) in heights.iter().enumerate() {
                let x = r.left() + r.width() * (0.15 + i as f32 * 0.19);
                let half = r.height() * 0.5 * h;
                let cy = r.center().y;
                p.line_segment(
                    [Pos2::new(x, cy - half), Pos2::new(x, cy + half)],
                    Stroke::new(1.6, c),
                );
            }
        }
        NavIcon::Doc => {
            for (i, w) in [0.85f32, 0.65, 0.78, 0.5].iter().enumerate() {
                let y = r.top() + 2.0 + i as f32 * 3.6;
                p.line_segment(
                    [Pos2::new(r.left(), y), Pos2::new(r.left() + r.width() * w, y)],
                    stroke,
                );
            }
        }
        NavIcon::Sliders => {
            for (i, x) in [0.25f32, 0.5, 0.75].iter().enumerate() {
                let x = r.left() + r.width() * x;
                p.line_segment(
                    [Pos2::new(x, r.top()), Pos2::new(x, r.bottom())],
                    Stroke::new(1.2, c),
                );
                let y = [0.30f32, 0.65, 0.45][i];
                p.circle_filled(
                    Pos2::new(x, r.top() + r.height() * y),
                    2.2,
                    c,
                );
            }
        }
        NavIcon::Tag => {
            // Une étiquette penchée : un rectangle avec un coin coupé et un
            // trou rond, dessiné en traits plutôt qu'en glyphe de police.
            let pts = vec![
                Pos2::new(r.left() + r.width() * 0.10, r.top() + r.height() * 0.18),
                Pos2::new(r.left() + r.width() * 0.62, r.top() + r.height() * 0.18),
                Pos2::new(r.right() - r.width() * 0.08, r.center().y),
                Pos2::new(r.left() + r.width() * 0.62, r.bottom() - r.height() * 0.18),
                Pos2::new(r.left() + r.width() * 0.10, r.bottom() - r.height() * 0.18),
            ];
            p.add(egui::Shape::closed_line(pts, stroke));
            p.circle_filled(
                Pos2::new(r.left() + r.width() * 0.26, r.center().y),
                1.6,
                c,
            );
        }
        NavIcon::Folder => {
            // Un dossier : un onglet en haut à gauche, corps arrondi en bas.
            let tab = Rect::from_min_size(
                Pos2::new(r.left(), r.top() + r.height() * 0.16),
                Vec2::new(r.width() * 0.42, r.height() * 0.22),
            );
            p.rect_filled(tab, 1, c);
            p.rect_stroke(
                Rect::from_min_size(
                    Pos2::new(r.left(), r.top() + r.height() * 0.30),
                    Vec2::new(r.width(), r.height() * 0.58),
                ),
                2,
                stroke,
                StrokeKind::Inside,
            );
        }
    }
}

fn confirm_dialog(
    ctx: &egui::Context,
    id: &str,
    title: &str,
    body: &str,
    confirm: &str,
) -> (bool, bool) {
    let mut yes = false;
    let mut no = false;
    let resp = Modal::new(Id::unique(id))
        .frame(
            Frame::new()
                .fill(CARD)
                .stroke(Stroke::new(1.0, BORDER))
                .corner_radius(16)
                .inner_margin(22),
        )
        .show(ctx, |ui| {
            ui.set_width(390.0);
            ui.label(RichText::new(title).size(18.0).color(INK));
            ui.add_space(6.0);
            ui.label(RichText::new(body).size(12.0).color(INK_SOFT));
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                if ghost_button(ui, "Annuler", 86.0).clicked() {
                    no = true;
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let btn = egui::Button::new(
                        RichText::new(confirm).size(11.5).color(Color32::WHITE),
                    )
                    .fill(CORAL)
                    .stroke(Stroke::NONE)
                    .corner_radius(9)
                    .min_size(Vec2::new(0.0, 34.0));
                    if ui.add(btn).clicked() {
                        yes = true;
                    }
                });
            });
        });
    if resp.backdrop_response.clicked() {
        no = true;
    }
    (yes, no)
}
