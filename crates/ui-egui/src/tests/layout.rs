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
            h.ctx.set_theme(if dark { egui::ThemePreference::Dark } else { egui::ThemePreference::Light });
            h.set_size(vec2(1600., 1000.));
            h.run();
            h.render().unwrap().save(std::path::Path::new(&folder).join(format!("layout-{name}-{width}.png"))).unwrap();
        }
    }
}

/// The window the design's widths make, at 1600 × 1000.
fn design(mode: crate::tool_box::Mode) -> Harness<'static, BimApp> {
    crate::tool_box::use_design_widths();
    crate::tool_box::set_mode(mode);
    let mut h = bimcraft(SAMPLE);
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
