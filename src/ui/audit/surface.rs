//! The window is one surface: no frame around it, and the console, the curves and the terminal's
//! screen across it, from edge to edge.

use super::*;

/// The rectangles filled with `color`, with the roundness of their corners.
fn filled(harness: &Harness<'_, App>, color: Color32) -> Vec<(Rect, egui::CornerRadius)> {
    fn look(shape: &egui::Shape, color: Color32, found: &mut Vec<(Rect, egui::CornerRadius)>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| look(shape, color, found)),
            egui::Shape::Rect(rect) if rect.fill == color => found.push((rect.rect, rect.corner_radius)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &harness.output().shapes {
        look(&clipped.shape, color, &mut found);
    }
    found
}

/// The controls' surface fills the window, square; the dark areas go from its left edge to its
/// right one, square too: two of them with the curves, one otherwise.
#[test]
fn the_window_has_no_frame() {
    for size in [WINDOW, LEAST] {
        let window = Rect::from_min_size(Pos2::ZERO, size);
        for theme in [Theme::Light, Theme::Dark] {
            let card = Palette::of(matches!(theme, Theme::Dark)).card;
            for screen in [Screen::Line, Screen::Terminal, Screen::Curves] {
                let (harness, _fake) = open(screen, theme, size, 1.0, false);
                let at = format!("{}, {}, {size:?}", screen.name(), theme_name(theme));
                assert!(filled(&harness, card).contains(&(window, egui::CornerRadius::ZERO)), "{at}: the surface does not fill the window");
                let dark: Vec<_> = filled(&harness, theme::CONSOLE).into_iter().filter(|(rect, _)| rect.width() > size.x / 2.0).collect();
                let both = matches!(screen, Screen::Curves) && size == WINDOW;
                assert_eq!(dark.len(), if both { 2 } else { 1 }, "{at}: {dark:?}");
                for (rect, corners) in dark {
                    assert_eq!((rect.left(), rect.right()), (0.0, size.x), "{at}: not from edge to edge");
                    assert_eq!(corners, egui::CornerRadius::ZERO, "{at}: rounded");
                }
            }
        }
    }
}
