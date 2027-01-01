//! The legend of the curves, in their bar: an entry a curve, which hides it or shows it again. Out
//! of the charts, where it stood over the curves.

use eframe::egui::{self, CornerRadius, Sense, Stroke, WidgetInfo, WidgetType};

use super::{View, theme};
use crate::plot::Plot;

/// The height of an entry, the room on each side of it, its dot, and the space before its name.
const HEIGHT: f32 = 28.0;
const SIDE: f32 = 8.0;
const DOT: f32 = 10.0;
const DOT_GAP: f32 = 6.0;

/// The entries of the curves of `plot`, within `room` points: they scroll when there are too many
/// for it, by the wheel, by a drag of a finger, and by Tab.
pub(super) fn legend(ui: &mut egui::Ui, plot: &Plot, view: &mut View, id: egui::Id, room: f32) {
    view.pointed = None;
    if plot.is_empty() {
        return;
    }
    ui.scope(|ui| {
        ui.style_mut().always_scroll_the_only_direction = true;
        // The sides that hide entries fade, over the room beside an entry, never over its name.
        ui.spacing_mut().scroll.fade.size = SIDE;
        egui::ScrollArea::horizontal().id_salt(id.with("legend")).min_scrolled_width(0.0).max_width(room).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for (index, curve) in plot.curves().iter().enumerate() {
                    let response = entry(ui, &curve.name, theme::curve(index), !view.hidden.contains(&curve.name));
                    if response.hovered() {
                        view.pointed = Some(curve.name.clone());
                    }
                    if response.clicked() {
                        let others = || plot.curves().iter().map(|other| &other.name).filter(|other| **other != curve.name);
                        if ui.input(|input| input.modifiers.alt) {
                            // That curve alone; alone already, all of them.
                            let alone = !view.hidden.contains(&curve.name) && others().all(|other| view.hidden.contains(other));
                            view.hidden = if alone { Default::default() } else { others().cloned().collect() };
                        } else if !view.hidden.remove(&curve.name) {
                            view.hidden.insert(curve.name.clone());
                        }
                    }
                }
            });
        });
    });
}

/// A curve's entry: its dot, full while it is shown, a ring once hidden (not told by the colour
/// alone, WCAG 1.4.1), then its name.
fn entry(ui: &mut egui::Ui, name: &str, color: egui::Color32, shown: bool) -> egui::Response {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let text = ui.painter().layout_no_wrap(name.to_owned(), font, egui::Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(SIDE + DOT + DOT_GAP + text.size().x + SIDE, HEIGHT), Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, shown, name));
    // In view once the keyboard reaches it (WCAG 2.4.11).
    if response.gained_focus() {
        response.scroll_to_me(None);
    }
    if response.hovered() {
        ui.painter().rect_filled(rect, CornerRadius::same(6), theme::Palette::of(true).card);
    }
    let center = egui::pos2(rect.left() + SIDE + DOT / 2.0, rect.center().y);
    if shown {
        ui.painter().circle_filled(center, DOT / 2.0, color);
    } else {
        ui.painter().circle_stroke(center, DOT / 2.0 - 0.75, Stroke::new(1.5_f32, color));
    }
    let ink = if shown || response.hovered() { theme::CONSOLE_TEXT } else { theme::CONSOLE_TIME };
    ui.painter().galley(egui::pos2(center.x + DOT / 2.0 + DOT_GAP, rect.center().y - text.size().y / 2.0), text, ink);
    response.on_hover_text(if shown {
        tr!("Masquer « {name} » ; avec Alt, la montrer seule", "Hide \"{name}\"; with Alt, show it alone")
    } else {
        tr!("Montrer « {name} » ; avec Alt, la montrer seule", "Show \"{name}\"; with Alt, show it alone")
    })
}
