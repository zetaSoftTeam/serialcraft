//! The application's sections of the settings: "Appearance" and "About", with the licences.

use eframe::egui::{self, Align, RichText};

use super::super::updates::Checking;
use super::rows::plain_row;
use super::{CONTROL_HEIGHT, NAME_WIDTH, PROFILE_WIDTH, Palette, Tone, Updates, Window, theme, widgets};
use crate::licences;
use crate::settings::{Language, Settings, Theme};
use crate::update::{self, Failure, Outcome};

/// zetaSoft's logo in "About": 48 points, its whole 96 pixels on a screen of 2 pixels a point.
const LOGO_SIDE: f32 = 48.0;
/// The heights of the list of the components and of a licence's text, each scrolled in itself: at
/// most, and at least when it is longer, as egui would shrink an area that begins low in the section
/// to 64 points.
const LIST_HEIGHT: f32 = 220.0;
const TEXT_HEIGHT: f32 = 320.0;

/// SerialCraft, its version, who makes it, whether a newer version is out (at start, or at a click),
/// and the licences of what it is made of: each component, the texts of its licence at a click,
/// and the whole record written to a file. The record is read the first time this section shows.
pub(super) fn about(ui: &mut egui::Ui, window: &mut Window, settings: &mut Settings, updates: &mut Updates) {
    let dark = ui.visuals().dark_mode;
    let palette = Palette::of(dark);
    let notices = licences::bundled();
    let count = notices.components.len();
    ui.horizontal(|ui| {
        // zetaSoft's logo, a link to its site as the name beside it.
        widgets::zetasoft_logo(ui, LOGO_SIDE);
        ui.vertical(|ui| {
            ui.label(RichText::new(t!("SerialCraft · Console série", "SerialCraft · Serial console")).strong());
            ui.label(RichText::new(tr!("Version {}", "Version {}", env!("CARGO_PKG_VERSION"))).color(palette.muted));
            widgets::link(ui, "zetaSoft · zetasoft.fr", widgets::ZETASOFT);
        });
    });
    ui.add_space(4.0);
    update_rows(ui, settings, updates);
    ui.add_space(4.0);
    // SerialCraft's own licence, its text carried as the components' are.
    ui.label(format!("© {} {} · Eclipse Public License 2.0 (EPL-2.0)", licences::YEAR, licences::HOLDER));
    // Where its source is, said as each component's is.
    ui.label(RichText::new(tr!("Source : {}", "Source: {}", licences::SOURCE)).color(palette.muted));
    egui::CollapsingHeader::new(t!("Lire la licence de SerialCraft", "Read SerialCraft's licence")).id_salt("about-own-licence").show(ui, |ui| {
        licence_area(ui, "about-own-text", |ui| {
            ui.add(egui::Label::new(RichText::new(licences::own_licence()).monospace().size(12.0)).extend());
        });
    });
    ui.add_space(8.0);
    ui.label(tr!(
        "SerialCraft est fait de {count} composants libres. Leurs licences demandent que leurs mentions accompagnent chaque copie : les voici, avec leurs textes.",
        "SerialCraft is made of {count} open components. Their licences ask that their notices go with every copy: here they are, with their texts."
    ));
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let save = theme::secondary_button(ui, t!("Enregistrer les mentions…", "Save the notices…"), true).on_hover_text(t!(
            "La licence de SerialCraft et toutes les mentions de ses composants, dans un fichier texte à joindre à une copie de SerialCraft",
            "SerialCraft's licence and every notice of its components, in a text file to go with a copy of SerialCraft"
        ));
        if save.clicked() {
            window.about_saved = save_notices().or(window.about_saved.take());
        }
        if let Some((said, failed)) = &window.about_saved {
            ui.label(RichText::new(said).color(if *failed { palette.tone(Tone::Bad, dark) } else { palette.muted }));
        }
    });
    ui.add_space(12.0);
    // A label that stays when a name is typed (WCAG 3.3.2), the first word of the field's name
    // (2.5.3).
    ui.horizontal(|ui| {
        ui.label(t!("Chercher", "Search"));
        let search = ui.add(
            egui::TextEdit::singleline(&mut window.about_search)
                .hint_text(t!("Un composant ou une licence", "A component or a licence"))
                .desired_width(PROFILE_WIDTH + NAME_WIDTH)
                .min_size(egui::vec2(0.0, CONTROL_HEIGHT))
                .vertical_align(Align::Center),
        );
        widgets::name(&search, t!("Chercher un composant ou une licence", "Search for a component or a licence"));
    });
    let wanted = window.about_search.trim().to_lowercase();
    let shown: Vec<&licences::Component> = notices
        .components
        .iter()
        .filter(|component| wanted.is_empty() || component.name.to_lowercase().contains(&wanted) || component.licence.to_lowercase().contains(&wanted))
        .collect();
    ui.label(RichText::new(tr!("{} sur {count}", "{} of {count}", shown.len())).small().color(palette.muted));
    let mut list = egui::ScrollArea::vertical().id_salt("about-components").max_height(LIST_HEIGHT).min_scrolled_height(LIST_HEIGHT).auto_shrink([false, true]);
    if let Some(bottom) = window.about_reveal.take() {
        // The last row in view, just above its licence: a screen reader chooses one without
        // scrolling to it. By its place: a scroll asked to the row takes for the list's view the
        // part of it that shows in the section.
        list = list.vertical_scroll_offset((bottom - LIST_HEIGHT).max(0.0));
    }
    list.show(ui, |ui| {
        let top = ui.min_rect().top();
        for component in shown {
            let label = component.label();
            let chosen = window.about_chosen.as_deref() == Some(label.as_str());
            let row = widgets::choice(ui, chosen, format!("{label} · {}", component.licence));
            if row.clicked() {
                window.about_reveal = (!chosen).then_some(row.rect.bottom() - top);
                window.about_chosen = (!chosen).then_some(label);
            }
        }
    });
    let Some(component) = window.about_chosen.as_deref().and_then(|label| notices.components.iter().find(|component| component.label() == label)) else {
        return;
    };
    ui.add_space(12.0);
    let title = ui.label(RichText::new(format!("{} · {}", component.label(), component.licence)).strong());
    if window.about_reveal.is_some() {
        title.scroll_to_me(Some(Align::TOP));
    }
    // Plain text, to read and to copy.
    ui.label(tr!("Source : {}", "Source: {}", component.source));
    if let Some(repository) = &component.repository {
        ui.label(tr!("Dépôt : {repository}", "Repository: {repository}"));
    }
    ui.label(RichText::new(tr!("Dans le programme pour : {}", "In the program for: {}", component.systems.join(", "))).color(palette.muted));
    ui.add_space(6.0);
    licence_area(ui, "about-texts", |ui| {
        for text in notices.texts_of(component) {
            ui.label(RichText::new(&text.title).small().color(palette.muted));
            ui.add(egui::Label::new(RichText::new(&text.body).monospace().size(12.0)).extend());
            ui.add_space(8.0);
        }
    });
}

/// The area a licence is read in: each line whole, as the licence lays it out, so that it scrolls
/// sideways too. Its bars have their own room, at their widest: laid over the text, as egui does,
/// the lower one hid the last line in view.
fn licence_area(ui: &mut egui::Ui, id: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.scope(|ui| {
        let scroll = &mut ui.spacing_mut().scroll;
        scroll.floating_allocated_width = scroll.bar_width;
        egui::ScrollArea::both().id_salt(id).max_height(TEXT_HEIGHT).min_scrolled_height(TEXT_HEIGHT).auto_shrink([false, true]).show(ui, add);
    });
}

/// "Check for updates" and what it found, on one row: the button, then the state; under them, the
/// technical detail of a failure on a line of its own, then the switch of the check at start. While
/// GitHub is asked, a click more asks nothing. The state is one status for screen readers, announced
/// politely when its words change (WCAG 4.1.3); a newer version comes with a link to its page.
fn update_rows(ui: &mut egui::Ui, settings: &mut Settings, updates: &mut Updates) {
    let dark = ui.visuals().dark_mode;
    let palette = Palette::of(dark);
    ui.horizontal(|ui| {
        let button = theme::secondary_button(ui, t!("Vérifier les mises à jour", "Check for updates"), true)
            .on_hover_text(t!("Demande à GitHub la dernière version publiée de SerialCraft.", "Asks GitHub for the latest published version of SerialCraft."));
        if button.clicked() {
            updates.ask(ui.ctx(), false);
        }
        let Some(state) = updates.shown() else {
            return;
        };
        let (said, color) = match state {
            Checking::Asked(_) => (t!("Vérification…", "Checking…").to_owned(), palette.muted),
            Checking::Found(Outcome::UpToDate { latest }) => (
                tr!(
                    "SerialCraft est à jour : la dernière version publiée est {latest}.",
                    "SerialCraft is up to date: the latest version published is {latest}."
                ),
                palette.tone(Tone::Good, dark),
            ),
            Checking::Found(Outcome::Newer { latest }) => (tr!("SerialCraft {latest} est disponible.", "SerialCraft {latest} is available."), palette.text),
            Checking::Found(Outcome::Failed(failure)) => {
                (tr!("Vérification impossible : {}.", "Could not check: {}.", reason(failure)), palette.tone(Tone::Bad, dark))
            }
        };
        let id = egui::Id::new("update-state");
        let shown = ui.scope_builder(egui::UiBuilder::new().id(id), |ui| {
            ui.ctx().accesskit_node_builder(ui.unique_id(), |node| {
                node.set_role(egui::accesskit::Role::Status);
                node.set_live(egui::accesskit::Live::Polite);
                node.set_label(said.as_str());
            });
            ui.add(egui::Label::new(RichText::new(&said).color(color)).wrap());
        });
        ui.ctx().accesskit_node_builder(id, |node| node.set_bounds(widgets::bounds(shown.response.rect)));
        if matches!(state, Checking::Found(Outcome::Newer { .. })) {
            widgets::link(ui, t!("Page de la version", "The release's page"), update::PAGE);
        }
    });
    // What the system said, for whoever looks for the cause: apart from the sentence, muted.
    if let Some(Checking::Found(Outcome::Failed(Failure::Unreachable(detail)))) = updates.shown() {
        ui.label(RichText::new(tr!("Détail technique : {detail}", "Technical detail: {detail}")).color(palette.muted));
    }
    widgets::switch(
        ui,
        &mut settings.check_at_start,
        t!("Vérifier les mises à jour à l'ouverture", "Check for updates at start"),
        t!(
            "À chaque ouverture, SerialCraft demande à GitHub sa dernière version publiée. Coupé : seulement au clic du bouton.",
            "At each start, SerialCraft asks GitHub for its latest published version. Off: only when you click the button."
        ),
    );
}

/// Why a check found nothing, said.
fn reason(failure: &Failure) -> String {
    match failure {
        Failure::Timeout => tr!("pas de réponse de GitHub en {} s", "no answer from GitHub within {} s", update::DEADLINE.as_secs()),
        // Its detail goes on a line of its own.
        Failure::Unreachable(_) => t!("GitHub injoignable", "GitHub could not be reached").to_owned(),
        Failure::Limited => t!(
            "GitHub limite les vérifications sans compte à 60 par heure, réessayez plus tard",
            "GitHub allows 60 checks an hour without an account, try again later"
        )
        .to_owned(),
        Failure::Status(status, message) if message.is_empty() => tr!("GitHub répond {status}", "GitHub answers {status}"),
        Failure::Status(status, message) => tr!("GitHub répond {status} ({message})", "GitHub answers {status} ({message})"),
        Failure::Unreadable => t!("réponse de GitHub illisible", "GitHub's answer could not be read").to_owned(),
    }
}

/// SerialCraft's licence and the whole record of its components' written where one asks: where it went, or
/// why it did not (then true).
fn save_notices() -> Option<(String, bool)> {
    let path = super::files::save_dialog(
        t!("Enregistrer les mentions de licences", "Save the licence notices"),
        "SerialCraft-LICENSES.txt",
        super::files::Saved::Notices,
    )?;
    Some(match std::fs::write(&path, licences::everything()) {
        Ok(()) => (tr!("Écrites dans {}", "Written to {}", path.display()), false),
        Err(error) => (tr!("Pas écrites : {error}", "Not written: {error}"), true),
    })
}

pub(super) fn look(ui: &mut egui::Ui, settings: &mut Settings) {
    plain_row(
        ui,
        t!("Thème", "Theme"),
        t!("Celui du système suit ses changements ; la console reste sombre.", "The system's follows its changes; the console stays dark."),
        |ui| {
            widgets::segmented(
                ui,
                &mut settings.theme,
                &[(Theme::System, t!("Système", "System")), (Theme::Light, t!("Clair", "Light")), (Theme::Dark, t!("Sombre", "Dark"))],
                t!("Le thème de la fenêtre", "The window's theme"),
            );
        },
    );
    plain_row(ui, t!("Langue", "Language"), t!("La langue de la fenêtre.", "The window's language."), |ui| {
        widgets::segmented(
            ui,
            &mut settings.language,
            &[(Language::French, "Français"), (Language::English, "English")],
            t!("Français ou anglais", "French or English"),
        );
    });
}
