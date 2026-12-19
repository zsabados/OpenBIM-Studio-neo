//! The start page as the design draws it (board 03): two cards over the ASCII landscape, "OpenBIM Studio" with its four pills
//! on the left and the recent projects on the right. Clicks go through the page's own `Click`s.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use bimcraft_i18n::msg;
use egui::{Align2, Color32, CornerRadius, FontId, Frame, Margin, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

use super::{BimApp, Click, Fact};
use crate::lang::t;
use crate::style::{self, pal};

const CARD: f32 = 220.0;
const WIDE: f32 = 560.0;
const GAP: f32 = 24.0;

/// A card's ground: white at 90%, a 1 px #DCDCDC border, radius 12.
fn card() -> Frame {
    Frame::new()
        .fill(Color32::from_rgba_unmultiplied(255, 255, 255, 230))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0xDC, 0xDC, 0xDC)))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
}

/// A pill the card's whole width: filled in the accent (the main action) or white with a #DCDCDC border.
fn pill(ui: &mut Ui, label: &str, hint: &str, main: bool) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
    let (fill, ink, edge) = if main {
        (if r.hovered() { pal().accent.gamma_multiply(0.9) } else { pal().accent }, Color32::WHITE, pal().accent)
    } else {
        (if r.hovered() { Color32::from_rgb(0xF0, 0xF4, 0xF8) } else { Color32::WHITE }, pal().text, Color32::from_rgb(0xDC, 0xDC, 0xDC))
    };
    let p = ui.painter();
    p.rect(rect, CornerRadius::same(7), fill, Stroke::new(1.0, edge), StrokeKind::Inside);
    p.text(rect.left_center() + vec2(12.0, 0.0), Align2::LEFT_CENTER, label, FontId::proportional(12.5), ink);
    if !hint.is_empty() {
        p.text(rect.right_center() - vec2(12.0, 0.0), Align2::RIGHT_CENTER, hint, FontId::monospace(10.5), pal().muted);
    }
    r
}

/// A date as the board writes it: today, yesterday, or day/month.
fn short_date(when: SystemTime) -> String {
    let secs = SystemTime::now().duration_since(when).unwrap_or_default().as_secs();
    match secs / 86_400 {
        0 => t(msg!("today")).to_string(),
        1 => t(msg!("yesterday")).to_string(),
        _ => {
            // The civil date of `when`, from days since 1970 (Howard Hinnant's algorithm), in UTC.
            let days = when.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400) as i64 + 719_468;
            let era = days.div_euclid(146_097);
            let doe = days.rem_euclid(146_097);
            let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
            let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
            let mp = (5 * doy + 2) / 153;
            let day = doy - (153 * mp + 2) / 5 + 1;
            let month = if mp < 10 { mp + 3 } else { mp - 9 };
            let _ = era;
            format!("{day:02}/{month:02}")
        }
    }
}

impl BimApp {
    /// The two cards, under the bar.
    pub(super) fn start_design(&mut self, ui: &mut Ui, click: &mut Option<Click>) {
        let full = ui.available_width();
        let left = (full * 0.06).max(24.0);
        let wide = WIDE.min((full - left - CARD - GAP - 26.0).max(280.0));
        ui.add_space(40.0);
        ui.horizontal_top(|ui| {
            ui.add_space(left);
            ui.spacing_mut().item_spacing.x = GAP;
            ui.vertical(|ui| {
                ui.set_width(CARD);
                card().show(ui, |ui| {
                    ui.set_width(CARD - 28.0);
                    self.start_card(ui, click);
                });
            });
            ui.vertical(|ui| {
                ui.set_width(wide);
                card().show(ui, |ui| {
                    ui.set_width(wide - 28.0);
                    self.recent_card(ui, click);
                });
            });
        });
    }

    fn start_card(&mut self, ui: &mut Ui, click: &mut Option<Click>) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), Sense::hover());
            crate::icons::paint_app(ui.painter(), rect, pal().text);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                ui.label(RichText::new("OpenBIM Studio").font(style::semibold(14.0)).color(pal().text));
                ui.label(RichText::new(t(msg!("Start · Choose a project"))).size(11.0).color(Color32::from_rgb(0x75, 0x75, 0x75)));
            });
        });
        ui.add_space(8.0);
        let y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, pal().border));
        ui.add_space(10.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        if pill(ui, &format!("+  {}", t(msg!("New project"))), "", true).clicked() {
            *click = Some(Click::New);
        }
        if pill(ui, t(msg!("Open .ifc file…")), "", false).clicked() {
            *click = Some(Click::Open);
        }
        if pill(ui, t(msg!("Import standards…")), "", false).clicked() {
            self.standards_dialog = Some(crate::standards::StandardsDialog::new(&self.session.model));
        }
        if pill(ui, t("Settings"), "Ctrl+,", false).clicked() {
            self.settings_page = Some(crate::settings::Page::Interface);
        }
    }

    fn recent_card(&mut self, ui: &mut Ui, click: &mut Option<Click>) {
        ui.label(RichText::new(t(msg!("Recent projects"))).font(style::semibold(13.0)).color(pal().text));
        ui.add_space(6.0);
        let y = ui.cursor().top();
        ui.painter().hline(ui.max_rect().x_range(), y, Stroke::new(1.0, pal().border));
        ui.add_space(10.0);
        let files: Vec<(String, PathBuf)> = self.recent.labels().into_iter().zip(self.recent.paths().iter().cloned()).collect();
        ui.spacing_mut().item_spacing.y = 8.0;
        for (label, path) in files.iter().take(8) {
            let fact = self.home.facts.get(path).copied();
            self.recent_row(ui, label, path, fact, click);
        }
        // The drop box, always last: the only thing here with no recents.
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::hover());
        super::dashed(ui, rect.shrink(1.0));
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            t(msg!("Drop an .ifc file anywhere on this ASCII landscape to open it at once.")),
            FontId::proportional(12.0),
            pal().muted,
        );
    }

    fn recent_row(&mut self, ui: &mut Ui, label: &str, path: &Path, fact: Option<Fact>, click: &mut Option<Click>) {
        let missing = fact.is_some_and(|f| !f.found);
        let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 56.0), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
        let fill = if r.hovered() && !missing { Color32::from_rgb(0xF0, 0xF4, 0xF8) } else { Color32::WHITE };
        let p = ui.painter();
        p.rect(rect, CornerRadius::same(9), fill, Stroke::new(1.0, pal().border), StrokeKind::Inside);
        let ink = if missing { Color32::from_rgb(0x75, 0x75, 0x75) } else { pal().text };
        p.text(rect.left_top() + vec2(14.0, 18.0), Align2::LEFT_CENTER, label, FontId::proportional(13.0), ink);
        p.with_clip_rect(Rect::from_min_max(rect.min, pos2(rect.right() - 150.0, rect.bottom()))).text(
            rect.left_top() + vec2(14.0, 38.0),
            Align2::LEFT_CENTER,
            path.to_string_lossy(),
            FontId::monospace(11.0),
            Color32::from_rgb(0x75, 0x75, 0x75),
        );
        if missing {
            // The dashed "absent" seal and the two ways out, at the right.
            let seal = Rect::from_center_size(pos2(rect.right() - 190.0, rect.center().y), vec2(56.0, 20.0));
            super::dashed(ui, seal);
            ui.painter().text(seal.center(), Align2::CENTER_CENTER, t(msg!("absent")), FontId::proportional(10.5), pal().muted);
            let locate = Rect::from_center_size(pos2(rect.right() - 108.0, rect.center().y), vec2(60.0, 22.0));
            let forget = Rect::from_center_size(pos2(rect.right() - 36.0, rect.center().y), vec2(56.0, 22.0));
            for (button, name, which) in [(locate, msg!("Locate"), 0), (forget, msg!("Remove"), 1)] {
                let b = ui.interact(button, r.id.with(which), Sense::click());
                ui.painter().rect(
                    button,
                    CornerRadius::same(5),
                    Color32::WHITE,
                    Stroke::new(1.0, Color32::from_rgb(0xDC, 0xDC, 0xDC)),
                    StrokeKind::Inside,
                );
                ui.painter().text(button.center(), Align2::CENTER_CENTER, t(name), FontId::proportional(11.0), pal().text);
                if b.clicked() {
                    *click = Some(if which == 0 { Click::Open } else { Click::Forget(path.to_path_buf()) });
                }
            }
        } else {
            if let Some(changed) = fact.and_then(|f| f.changed) {
                ui.painter().text(
                    rect.right_top() + vec2(-14.0, 18.0),
                    Align2::RIGHT_CENTER,
                    short_date(changed),
                    FontId::monospace(11.0),
                    Color32::from_rgb(0x75, 0x75, 0x75),
                );
            }
            if r.clicked() {
                *click = Some(Click::Recent(path.to_path_buf()));
            }
        }
    }
}
