//! The look of the screens, kept by figures: the curves stand out of their grid, the horizontal
//! marks are in full colour, the legend hides and shows from the bar, the profile is chosen where it
//! is changed, a text stands at the same distance from the edge of every row and every field.

use super::*;

/// The straight lines painted within `area` in the last frame: the colour of each.
fn lines_in(harness: &Harness<'_, App>, area: Rect) -> Vec<Color32> {
    fn look(shape: &egui::Shape, area: Rect, found: &mut Vec<Color32>) {
        match shape {
            egui::Shape::Vec(shapes) => shapes.iter().for_each(|shape| look(shape, area, found)),
            egui::Shape::LineSegment { points, stroke } if points.iter().all(|point| area.contains(*point)) => found.push(stroke.color),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &harness.output().shapes {
        look(&clipped.shape, area.expand(1.0), &mut found);
    }
    found
}

/// The charts of the last frame, from the higher to the lower: their names, and where they stand.
fn charts(harness: &Harness<'_, App>) -> Vec<(String, Rect)> {
    elements(harness).into_iter().filter(|element| element.name.starts_with("Courbes :")).map(|element| (element.name, element.rect)).collect()
}

/// What a chart says of its curves to screen readers.
fn said(harness: &Harness<'static, App>, chart: &str) -> String {
    harness.get_by(|node| node.label().as_deref() == Some(chart)).accesskit_node().description().unwrap_or_default()
}

/// The grid stays behind the curves: its strongest line has under half the contrast of the weakest
/// of their colours. Seen in the real window: egui_plot drew it in the colour of the text, at 15.5:1,
/// over curves at 7.5:1 to 10.7:1 (01/01/2027).
#[test]
fn the_grid_stays_behind_the_curves() {
    // The background of a chart: egui's dark field (egui_plot, extreme_bg_color).
    let back = Palette::of(true).field;
    let weakest = (0..6).map(|index| ratio(theme::curve(index), back)).fold(f64::MAX, f64::min);
    for (size, two) in [(WINDOW, false), (WINDOW, true), (LEAST, false)] {
        let (mut harness, _fake) = open(Screen::Curves, Theme::Light, size, 1.0, false);
        harness.state_mut().settings.edit_tab_profile(0, |profile| profile.plot_below = if two { vec!["hum".into()] } else { Vec::new() });
        harness.run();
        for (name, chart) in charts(&harness) {
            let lines = lines_in(&harness, chart);
            assert!(lines.len() >= 4, "« {name} »: {} lines of a grid", lines.len());
            let strongest = lines.iter().map(|line| ratio(over(*line, back), back)).fold(0.0, f64::max);
            assert!(strongest <= weakest / 2.0, "{size:?}, « {name} »: a line of the grid at {strongest:.2}:1, the weakest curve at {weakest:.2}:1");
            assert!(strongest >= 1.5, "{size:?}, « {name} »: no line of the grid seen, the strongest at {strongest:.2}:1");
        }
    }
}

/// Every mark of the horizontal axis is in full colour (WCAG 1.4.3), at any width and at any zoom:
/// egui_plot fades those between 60 and 80 points apart, down to nothing.
#[test]
fn every_horizontal_mark_is_in_full_colour() {
    use crate::plot::XAxis;
    for axis in [XAxis::Time, XAxis::Number] {
        let (mut harness, _fake) = open(Screen::Curves, Theme::Light, WINDOW, 1.0, false);
        harness.state_mut().settings.edit_tab_profile(0, |profile| profile.plot_x = axis);
        harness.get_by_label("Pause").click();
        harness.run();
        let mut seen = 0;
        // The whole part, then half of it, a quarter, an eighth: the marks at every distance.
        for zoom in 0..4 {
            for step in 0..12 {
                let size = egui::vec2(900.0 + 50.0 * step as f32, 720.0);
                harness.set_size(size);
                harness.run();
                let (_, chart) = charts(&harness).pop().expect("the chart");
                let under = Rect::from_min_max(chart.left_bottom() - egui::vec2(30.0, 0.0), chart.right_bottom() + egui::vec2(30.0, 20.0));
                let marks: Vec<(Rect, String, Color32)> =
                    texts(&harness).into_iter().filter(|(rect, text, _)| !text.trim().is_empty() && under.contains(rect.center())).collect();
                seen += marks.len();
                let faded: Vec<&str> = marks.iter().filter(|(_, _, color)| color.a() != 255).map(|(_, text, _)| text.as_str()).collect();
                assert!(faded.is_empty(), "{size:?}, {axis:?}, zoomed {zoom} time(s): faded {faded:?}");
            }
            harness.get_by_label("Rapprocher").click();
            harness.run();
        }
        assert!(seen > 100, "{axis:?}: {seen} marks seen under the chart");
    }
}

/// Two charts at the window's size by default, the console above them: the marks of the horizontal
/// axis are in view, whole. They fell under the edge of the curves' area, to be scrolled to, and the
/// fade of what scrolls greyed the lower curve.
#[test]
fn two_charts_show_their_horizontal_marks_at_the_default_size() {
    let (mut harness, _fake) = open(Screen::Curves, Theme::Light, WINDOW, 1.0, false);
    harness.state_mut().settings.edit_tab_profile(0, |profile| profile.plot_below = vec!["hum".into()]);
    harness.run();
    let (_, lower) = charts(&harness).pop().expect("the lower chart");
    let marks: Vec<(Rect, Rect, String)> = clipped_texts(&harness)
        .into_iter()
        .filter(|(rect, _, text)| !text.trim().is_empty() && rect.top() >= lower.bottom() && rect.center().y < lower.bottom() + 20.0)
        .filter(|(rect, _, _)| lower.expand2(egui::vec2(30.0, 0.0)).x_range().contains(rect.center().x))
        .collect();
    assert!(marks.len() >= 2, "{} marks under the lower chart", marks.len());
    for (rect, clip, text) in marks {
        assert!(clip.bottom() + 0.5 >= rect.bottom(), "« {text} » ends at {}, its area at {}", rect.bottom(), clip.bottom());
    }
}

/// An entry of the legend hides its curve and shows it again, by a click as by the keyboard, and
/// says which by its shape and to screen readers, not only by its colour (WCAG 1.4.1, 2.1.1).
#[test]
fn the_legend_hides_and_shows_a_curve() {
    let (mut harness, _fake) = open(Screen::Curves, Theme::Light, WINDOW, 1.0, false);
    let chart = "Courbes : temp, hum, wind";
    let state = |harness: &Harness<'static, App>| {
        let entry = legend(harness).into_iter().find(|entry| entry.name == "hum").expect("its entry");
        let checked = harness.get_by(|node| node.role() == Role::CheckBox && node.label().as_deref() == Some("hum")).accesskit_node().toggled();
        (marks_in(harness, entry.rect), checked == Some(egui::accesskit::Toggled::True), !said(harness, chart).contains("hum : masquée"))
    };
    assert_eq!(state(&harness), (vec!["disque"], true, true), "shown at first");
    harness.get_by_label("hum").click();
    harness.run();
    assert_eq!(state(&harness), (vec!["anneau"], false, false), "hidden by a click");
    harness.get_by_label("hum").click();
    harness.run();
    assert_eq!(state(&harness), (vec!["disque"], true, true), "shown again");
    harness.get_by_label("hum").focus();
    harness.run();
    harness.key_press(Key::Space);
    harness.run();
    assert_eq!(state(&harness), (vec!["anneau"], false, false), "hidden by the keyboard");
    // Alt and a click: that curve alone, then all of them, as egui_plot's own legend did.
    harness.get_by_label("temp").click_modifiers(Modifiers::ALT);
    harness.run();
    assert!(said(&harness, chart).contains("hum : masquée ; wind : masquée"), "temp alone: {}", said(&harness, chart));
    harness.get_by_label("temp").click_modifiers(Modifiers::ALT);
    harness.run();
    assert!(!said(&harness, chart).contains("masquée"), "all of them: {}", said(&harness, chart));
}

/// The pause brings its buttons into the bar without moving those there, nor the legend.
#[test]
fn the_pause_moves_nothing_in_the_bar() {
    let (mut harness, _fake) = open(Screen::Curves, Theme::Light, WINDOW, 1.0, false);
    let places = |harness: &Harness<'static, App>| {
        let still = ["Temps", "N°", "temp", "hum", "wind", "Part des mesures montrée", "Haut ou bas", "Effacer les courbes", "Exporter en CSV"];
        still.map(|name| harness.get_by(|node| node.label().as_deref() == Some(name)).rect())
    };
    let before = places(&harness);
    harness.get_by_label("Pause").click();
    harness.run();
    harness.get_by_label("Plus tôt");
    let after = places(&harness);
    assert!(before.iter().zip(&after).all(|(a, b)| (a.min - b.min).length() < 0.5), "running: {before:?}; paused: {after:?}");
}

/// A curve hidden stays hidden when it goes to the other chart: it was shown again there, each chart
/// keeping its own.
#[test]
fn a_hidden_curve_stays_hidden_in_the_other_chart() {
    let (mut harness, _fake) = open(Screen::Curves, Theme::Light, WINDOW, 1.0, false);
    harness.get_by_label("hum").click();
    harness.run();
    harness.state_mut().settings.edit_tab_profile(0, |profile| profile.plot_below = vec!["hum".into()]);
    harness.run();
    assert_eq!(said(&harness, "Courbes : hum"), "hum : masquée");
    harness.get_by_label("hum").click();
    harness.run();
    assert!(!said(&harness, "Courbes : hum").contains("masquée"), "shown again in the chart below: {}", said(&harness, "Courbes : hum"));
}

/// Twelve curves, the window at its least width, paused, its bar at its fullest: each entry of the
/// legend comes whole into the room between the axis and the buttons of the pause, by Tab too, and hides its
/// curve there.
#[test]
fn twelve_curves_are_all_reached_in_the_legend() {
    let (mut harness, fake) = open(Screen::Curves, Theme::Light, LEAST, 1.0, false);
    harness.state_mut().sessions[0].plot.clear();
    let names: Vec<String> = (1..=12).map(|n| format!("sonde{n}")).collect();
    for n in 0..3_usize {
        let line: Vec<String> = names.iter().enumerate().map(|(index, name)| format!("{name}={}", index * 10 + n)).collect();
        fake.device_sends(format!("{}\r\n", line.join(" ")).as_bytes());
        until(&mut harness, "measure", |app| app.sessions[0].plot.curves().first().is_some_and(|curve| curve.points().len() == n + 1));
    }
    harness.run();
    harness.get_by_label("Pause").click();
    harness.run();
    let room = |harness: &Harness<'static, App>| {
        let all = elements(harness);
        let find = |name: &str| all.iter().find(|element| element.name == name).unwrap_or_else(|| panic!("« {name} »")).rect;
        (find("N°").right(), find("Plus tôt").left())
    };
    let chart = format!("Courbes : {}", names.join(", "));
    for name in &names {
        harness.get_by_label(name).scroll_to_me();
        harness.run();
        let (from, to) = room(&harness);
        let entry = harness.get_by_label(name).rect();
        assert!(entry.left() >= from && entry.right() <= to, "« {name} » at {entry:?}, its room from {from} to {to}");
        harness.get_by_label(name).click();
        harness.run();
        assert!(said(&harness, &chart).contains(&format!("{name} : masquée")), "« {name} » not hidden by a click");
    }
    // By Tab, each comes into the same room (WCAG 2.4.11).
    unfocus(&mut harness);
    let mut met = Vec::new();
    for _ in 0..MOST_TABS {
        harness.key_press(Key::Tab);
        harness.run();
        let Some(entry) = focused(&harness).filter(|element| names.contains(&element.name)) else { continue };
        let (from, to) = room(&harness);
        assert!(entry.rect.left() >= from && entry.rect.right() <= to, "« {} » focused at {:?}, its room from {from} to {to}", entry.name, entry.rect);
        met.push(entry.name);
        if met.len() == names.len() {
            break;
        }
    }
    assert_eq!(met, names, "each entry once, in the order of the curves");
}

/// « Vous modifiez » stands in the six sections it is about, on the row of their title, and in none of
/// the four others; the list of the sections keeps its place from one to the other.
#[test]
fn the_profile_is_chosen_where_it_is_changed() {
    for size in [WINDOW, LEAST] {
        let mut places: Option<Vec<Rect>> = None;
        for (index, section) in Section::ALL.into_iter().enumerate() {
            let (harness, _fake) = open(Screen::Settings(section), Theme::Light, size, 1.0, false);
            let all = elements(&harness);
            let chooser = all.iter().find(|element| element.role == Role::ComboBox && element.name == "Vous modifiez");
            assert_eq!(chooser.is_some(), index < 6, "{size:?}, « {} »: the choice of the profile", section.title());
            if let Some(chooser) = chooser {
                let title = all.iter().find(|element| element.role == Role::Label && element.value == section.title()).expect("the section's title").rect;
                assert!(
                    title.y_range().contains(chooser.rect.center().y),
                    "{size:?}, « {} »: the title at {title:?}, the choice at {:?}",
                    section.title(),
                    chooser.rect
                );
            }
            // At the least size, the list scrolls to the section chosen: only its left edge is compared.
            let list: Vec<Rect> = Section::ALL
                .iter()
                .map(|other| {
                    let rect = all.iter().find(|element| element.role == Role::Button && element.name == other.title()).expect("its row").rect;
                    if size == LEAST { Rect::from_x_y_ranges(rect.x_range(), 0.0..=rect.height()) } else { rect }
                })
                .collect();
            let first = places.get_or_insert_with(|| list.clone());
            assert!(
                first.iter().zip(&list).all(|(a, b)| (a.min - b.min).length() < 0.5),
                "{size:?}, « {} » moves the list: {first:?}, then {list:?}",
                section.title()
            );
        }
    }
}

/// The distance from the edge of `rect` to its own `words` in it, or to the icon painted just before
/// them. Its own only: behind a menu, the marks of the curves move with the time.
fn inset(harness: &Harness<'_, App>, rect: Rect, words: &str) -> Option<f32> {
    let inside: Vec<(Rect, String)> =
        texts(harness).into_iter().filter(|(text, _, _)| rect.expand(1.0).contains_rect(*text)).map(|(text, said, _)| (text, said)).collect();
    let own = inside.iter().rposition(|(_, said)| said == words)?;
    let icon =
        own.checked_sub(1).map(|before| &inside[before]).filter(|(_, said)| !said.is_empty() && said.chars().all(|c| ('\u{e000}'..='\u{f8ff}').contains(&c)));
    Some(icon.map_or(inside[own].0.left(), |(text, _)| text.left().min(inside[own].0.left())) - rect.left())
}

/// What appeared since `before` and can be clicked: the rows of a menu just opened.
fn rows_since(harness: &Harness<'_, App>, before: &[NodeId]) -> Vec<Element> {
    elements(harness)
        .into_iter()
        .filter(|element| !before.contains(&element.id) && matches!(element.role, Role::Button | Role::RadioButton) && !element.called().starts_with("Menu"))
        .collect()
}

/// The text of every row of every menu and list starts `TEXT_MARGIN` points from the row's edge, or
/// further when it is centred, the point of the edge aside: two points only in egui's menus.
#[test]
fn every_menu_keeps_its_text_off_the_edge() {
    let check = |harness: &Harness<'static, App>, before: &[NodeId], menu: &str, least: usize| {
        // The rows in view: a long list scrolls, and draws no other.
        let rows: Vec<(String, f32)> =
            rows_since(harness, before).into_iter().filter_map(|row| inset(harness, row.rect, &row.called()).map(|inset| (row.called(), inset))).collect();
        assert!(rows.len() >= least, "{menu}: {} rows in view", rows.len());
        for (row, inset) in rows {
            assert!(inset + 1.1 >= theme::TEXT_MARGIN, "{menu}: « {row} » starts {inset:.1} points from its edge");
        }
    };
    let ids = |harness: &Harness<'static, App>| elements(harness).into_iter().map(|element| element.id).collect::<Vec<NodeId>>();
    // The menus a button opens, and the context menus.
    for (screen, opener, secondary, least) in [
        (Screen::Line, "Profil Carte Nano n°3", false, 4),
        (Screen::Curves, "Haut ou bas", false, 6),
        (Screen::Curves, "Séparation console et courbes", false, 3),
        (Screen::Line, "Console", true, 3),
        (Screen::Terminal, "Écran du terminal", true, 3),
    ] {
        let (mut harness, _fake) = open(screen, Theme::Light, WINDOW, 1.0, false);
        let before = ids(&harness);
        let node = harness.get_by(|node| node.label().as_deref() == Some(opener) && node.role() != Role::RadioButton);
        if secondary {
            node.click_secondary()
        } else {
            node.click()
        }
        harness.run();
        check(&harness, &before, opener, least);
    }
    // The lists: each opened by a click, and closed by another; in the settings, theirs, not those
    // of the window behind.
    let lists_of = |harness: &Harness<'static, App>| elements(harness).into_iter().filter(|element| element.role == Role::ComboBox).collect::<Vec<Element>>();
    let (line, _fake) = open(Screen::Line, Theme::Light, WINDOW, 1.0, false);
    let behind: Vec<NodeId> = lists_of(&line).into_iter().map(|list| list.id).collect();
    for (screen, lists) in [(Screen::Curves, 4), (Screen::Settings(Section::Link), 2), (Screen::Settings(Section::Devices), 1)] {
        let (mut harness, _fake) = open(screen, Theme::Light, WINDOW, 1.0, false);
        let mut shown = lists_of(&harness);
        if matches!(screen, Screen::Settings(_)) {
            shown.retain(|list| !behind.contains(&list.id));
        }
        assert!(shown.len() >= lists, "{}: {} lists shown, {lists} expected", screen.name(), shown.len());
        for list in shown {
            let before = ids(&harness);
            let click = |harness: &mut Harness<'static, App>| {
                harness.get_by(|node| node.locate().0 == list.id).click();
                harness.run();
            };
            click(&mut harness);
            check(&harness, &before, &format!("the list « {} »", list.called()), 1);
            click(&mut harness);
            assert!(rows_since(&harness, &before).is_empty(), "the list « {} » still open", list.called());
        }
    }
}

/// The text of every field starts `TEXT_MARGIN` points from its edge, its hint as what is typed: four
/// points only in egui's. And that edge is drawn (WCAG 1.4.11): a menu's style took it off.
#[test]
fn every_field_keeps_its_text_off_the_edge() {
    let mut seen = Vec::new();
    for screen in [
        Screen::Line,
        Screen::Pill,
        Screen::Settings(Section::Curves),
        Screen::Settings(Section::Profiles),
        Screen::Settings(Section::Devices),
        Screen::Settings(Section::About),
    ] {
        for renaming in [false, true] {
            let (mut harness, _fake) = open(screen, Theme::Light, WINDOW, 1.0, false);
            if renaming {
                let Some(pencil) = harness.query_all_by_label("Renommer").next() else { continue };
                pencil.click();
                harness.run();
            }
            let settings = harness.state().window.is_some();
            if settings && !renaming {
                // The second tab: its device has no name, and a field to give it one.
                harness.state_mut().settings.active = 1;
                harness.run();
            }
            for field in elements(&harness).into_iter().filter(|element| element.role == Role::TextInput && element.rect.height() < 50.0) {
                // The send line behind the settings is measured without them.
                if settings && field.name == "Ligne à envoyer" {
                    continue;
                }
                let words = if field.value.is_empty() { &field.placeholder } else { &field.value };
                let inset = inset(&harness, field.rect, words).unwrap_or_else(|| panic!("no text in « {} »", field.called()));
                assert!((inset - theme::TEXT_MARGIN).abs() <= 1.0, "« {} » starts {inset:.1} points from its edge", field.called());
                let edges = [Palette::of(false).control, Palette::of(false).accent].map(|color| stroked(&harness, color, 1.0)).concat();
                assert!(
                    edges.iter().any(|edge| edge.expand(2.0).contains_rect(field.rect) && edge.area() < field.rect.expand(3.0).area()),
                    "« {} » has no edge",
                    field.called()
                );
                seen.push(field.name);
            }
        }
    }
    seen.sort();
    seen.dedup();
    assert!(seen.len() >= 7, "{} fields seen: {seen:?}", seen.len());
}

/// The buttons beside the main one are told apart from it, in both themes: in the light one they
/// were nearly as dark, 1.12:1 from it.
#[test]
fn the_other_buttons_are_told_from_the_main_one() {
    for dark in [false, true] {
        let palette = Palette::of(dark);
        let apart = ratio(palette.primary, palette.secondary);
        assert!(apart >= 3.0, "dark {dark}: {apart:.2}:1 between the main button and the others");
    }
}
