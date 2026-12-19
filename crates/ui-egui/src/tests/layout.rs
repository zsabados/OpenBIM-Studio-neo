//! The window's layout, looked at: run with `BIMCRAFT_LAYOUT_UI_DUMP` a folder to write the sample house's window in each look.

use super::*;
use bimcraft_core::sample::SAMPLE;

/// The BIMCraft profile's window on the sample house, in each look and each width of the tools, to look at.
#[test]
fn the_layout_in_three_looks() {
    use crate::tool_box::Mode;
    let Ok(folder) = std::env::var("BIMCRAFT_LAYOUT_UI_DUMP") else { return };
    std::fs::create_dir_all(&folder).unwrap();
    crate::tool_box::use_design_widths();
    for (name, dark) in [("light", false), ("dark", true)] {
        for (width, mode) in [("44", Mode::OneColumn), ("76", Mode::TwoColumns), ("148", Mode::Names)] {
            crate::tool_box::set_mode(mode);
            let mut h = bimcraft(SAMPLE);
            h.state_mut().scheme = crate::style::Scheme::OpenBim;
            h.ctx.set_theme(if dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
            h.set_size(vec2(1600., 1000.));
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-{width}.png"))).unwrap();
            // A 3D view, where some tools of the plan are unavailable and show in the design's disabled grey.
            if width == "148" {
                h.state_mut().open_3d(None);
                h.run();
                h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-3d.png"))).unwrap();
                // The Essential list (the window's start) in a plan.
                // The View tab, whose Title Block, Place View and Tile Views stand disabled on a plan.
                h.state_mut().tab = crate::Tab::View;
                h.run();
                h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-disabled.png"))).unwrap();
                // The start page, with the ASCII landscape and the bar's menus.
                h.state_mut().toggle_home();
                h.set_size(vec2(1196., 700.));
                h.run();
                h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-home.png"))).unwrap();
                // The same page in Portuguese, with recent projects, one of them gone from its folder.
                let dir = std::path::Path::new(&folder).join("recentes");
                std::fs::create_dir_all(&dir).unwrap();
                let day = std::time::Duration::from_secs(86_400);
                h.state_mut().recent.push(&dir.join("Galpao Norte.ifc"));
                for (file, age) in [("Escola Municipal.ifc", 40), ("Reforma Ap 302.ifc", 1), ("Casa Silva.ifc", 0)] {
                    let path = dir.join(file);
                    std::fs::write(&path, b"ISO-10303-21;").unwrap();
                    std::fs::File::options()
                        .write(true)
                        .open(&path)
                        .unwrap()
                        .set_modified(std::time::SystemTime::now() - day * age)
                        .unwrap();
                    h.state_mut().recent.push(&path);
                }
                h.state_mut().lang = crate::lang::Lang::Portuguese;
                for _ in 0..30 {
                    h.run();
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-home-pt.png"))).unwrap();
                h.state_mut().lang = crate::lang::Lang::English;
                h.state_mut().recent.clear();
            }
        }
    }
}

/// The window the design's widths make, at 1600 × 1000.
fn design(mode: crate::tool_box::Mode) -> Harness<'static, BimApp> {
    crate::tool_box::use_design_widths();
    crate::tool_box::set_mode(mode);
    let mut h = bimcraft(SAMPLE);
    h.state_mut().scheme = crate::style::Scheme::OpenBim;
    h.set_size(vec2(1600., 1000.));
    h.run();
    h
}

#[test]
fn settings_and_the_navigator_stand_right_264_wide_and_the_tools_take_their_mode_s_width() {
    use crate::tool_box::Mode;
    for mode in Mode::ALL {
        let h = design(mode);
        let (left, right) = (panel_rect(&h, "left"), panel_rect(&h, "right"));
        assert!((right.width() - 264.0).abs() < 4.0, "{mode:?}: the right side is {} wide", right.width());
        assert!((left.width() - mode.width()).abs() < 12.0, "{mode:?}: the tools are {} wide, not {}", left.width(), mode.width());
    }
}

#[test]
fn the_drawing_keeps_78_percent_of_the_window_in_the_icon_widths() {
    use crate::tool_box::Mode;
    for mode in [Mode::OneColumn, Mode::TwoColumns] {
        let h = design(mode);
        let free = 1.0 - (panel_rect(&h, "left").width() + panel_rect(&h, "right").width()) / 1600.0;
        assert!(free >= 0.78, "{mode:?}: the drawing has {:.1}% of the width", free * 100.0);
    }
}

#[test]
fn the_icon_widths_still_name_each_tool_for_screen_readers_and_press_it() {
    let mut h = design(crate::tool_box::Mode::TwoColumns);
    press(&mut h, "Wall");
    assert!(matches!(h.state().tool, Tool::Wall(..)), "a click on the Wall icon takes the tool");
}

#[test]
fn the_open_view_is_a_solid_bar_of_the_accent_in_the_navigator() {
    let h = design(crate::tool_box::Mode::Names);
    fn walk(s: &egui::Shape, fill: egui::Color32, inside: egui::Rect, n: &mut usize) {
        match s {
            egui::Shape::Rect(r) if r.fill == fill && inside.contains_rect(r.rect) => *n += 1,
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, fill, inside, n)),
            _ => {}
        }
    }
    let mut bar = 0;
    h.output().shapes.iter().for_each(|c| walk(&c.shape, crate::style::pal().accent, h.state().browser_rect, &mut bar));
    assert!(bar >= 1, "the open view's row is filled with the accent: {bar}");
}

#[test]
fn two_columns_of_icons_put_two_tools_in_a_row() {
    let h = design(crate::tool_box::Mode::TwoColumns);
    let left = panel_rect(&h, "left");
    let tools: Vec<egui::Rect> = h
        .query_all(egui_kittest::kittest::By::new().role(Role::Button))
        .map(|n| n.rect())
        .filter(|r| left.contains_rect(*r) && r.width() < 40.0 && r.top() > left.top() + 60.0)
        .collect();
    assert!(!tools.is_empty());
    let mut tops: Vec<i32> = tools.iter().map(|r| r.top().round() as i32).collect();
    tops.sort();
    tops.dedup();
    assert!(tools.len() > tops.len() + 3, "{} tools stand in {} rows: two to a row", tools.len(), tops.len());
}

#[test]
fn the_view_control_bar_stays_under_the_drawing() {
    let h = design(crate::tool_box::Mode::TwoColumns);
    let view = h.state().view_rect;
    let scale = h.get_by_label("Scale").rect();
    assert!(scale.top() > view.center().y, "the scale stands in the bar at the foot of the view: {scale:?} in {view:?}");
}

#[test]
fn the_tools_width_is_kept_by_the_settings_file() {
    use crate::tool_box::Mode;
    let file = std::env::temp_dir().join(format!("bimcraft-ui-layout-{}", std::process::id())).join("settings.json");
    let _ = std::fs::remove_file(&file);
    let mut h = design(Mode::Names);
    h.state_mut().use_settings(file.clone());
    crate::tool_box::set_mode(Mode::OneColumn);
    h.run();
    h.run();
    let kept: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(kept["tools_width"], "one");
    crate::tool_box::set_mode(Mode::Names);
    let mut again = bimcraft(SAMPLE);
    again.state_mut().use_settings(file.clone());
    assert_eq!(crate::tool_box::mode(), Mode::OneColumn, "a window started on the file is as it was left");
    let _ = std::fs::remove_dir_all(file.parent().unwrap());
}

#[test]
fn the_essential_list_stands_first_and_more_tools_keeps_every_tab() {
    use crate::tool_box::Mode;
    let mut h = design(Mode::Names);
    for tool in ["Wall", "Door", "Window", "Floor", "Column", "Roof", "Level", "Room", "Dimension", "Text", "Measure"] {
        assert!(h.query_by_label(tool).is_some(), "Essential lacks {tool}");
    }
    // The tools that take a selection stand there, disabled, with none.
    let mv = h.query_by_label("Move").expect("Move is shown, not hidden");
    assert!(mv.accesskit_node().is_disabled(), "Move waits for a selection");
    // Wall is a tool of the list: a click picks it.
    press(&mut h, "Wall");
    assert!(matches!(h.state().tool, crate::Tool::Wall(_)));
    // The tabs stay under More tools: choosing one leaves the Essential list.
    crate::tool_box::set_essential(false);
    h.run();
    assert!(h.query_by_label("Curtain Wall").is_some(), "the Architecture tab's own list is back");
    crate::tool_box::set_essential(true);
}

#[test]
fn the_start_page_is_two_cards_with_four_pills_and_no_old_names() {
    let mut h = design(crate::tool_box::Mode::TwoColumns);
    h.state_mut().toggle_home();
    h.run();
    for label in ["New project", "Open .ifc file…", "Import standards…", "Settings"] {
        assert!(h.query_by_label_contains(label).is_some(), "the start card lacks {label}");
    }
    assert!(h.query_by_label_contains("BIMCraft").is_none(), "no BIMCraft on the start page");
    assert!(h.query_by_label_contains("MODELS").is_none() && h.query_by_label_contains("Back").is_none());
}
