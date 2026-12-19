//! The design's ASCII landscape (`assets/ascii-art-01.svg`, the project's own art): rows of characters in the accent, drawn
//! behind the start page and, as the same continuous sheet, under the top bar. The file is read as text: each `<text>` row of
//! it is a line of the art, so nothing here renders an SVG.

use std::sync::OnceLock;

use egui::{FontFamily, FontId, Painter, Rect, pos2};

static SVG: &str = include_str!("../assets/ascii-art-01.svg");

/// The art's rows, entities undone.
fn rows() -> &'static [String] {
    static ROWS: OnceLock<Vec<String>> = OnceLock::new();
    ROWS.get_or_init(|| {
        SVG.lines()
            .filter_map(|line| {
                let start = line.find("<text")?;
                let body = &line[line[start..].find('>')? + start + 1..];
                let text = &body[..body.find("</text>")?];
                Some(text.replace("&#160;", " ").replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">"))
            })
            .collect()
    })
}

/// Draws the art over `sheet` (the whole window), showing only what falls inside `clip`: the start page's page and the top bar
/// each show their part of one sheet, so the art runs on from the bar into the page.
pub fn paint(painter: &Painter, sheet: Rect, clip: Rect) {
    let rows = rows();
    let columns = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    if rows.is_empty() || columns == 0 || sheet.width() < 1.0 || sheet.height() < 1.0 {
        return;
    }
    let (cell_w, cell_h) = (sheet.width() / columns as f32, sheet.height() / rows.len() as f32);
    // A monospace glyph is about 0.6 of its size wide: the size that fills the cell's width, no taller than its height.
    let font = FontId::new((cell_w / 0.6).min(cell_h * 1.1).max(4.0), FontFamily::Monospace);
    let ink = crate::style::pal().accent.gamma_multiply(if crate::style::dark() { 0.4 } else { 0.38 });
    let painter = painter.with_clip_rect(clip);
    for (i, row) in rows.iter().enumerate() {
        let top = sheet.top() + i as f32 * cell_h;
        if top + cell_h < clip.top() || top > clip.bottom() {
            continue;
        }
        // Row by row on a fixed pitch: a galley for each row, drawn at the cell's width by letter spacing.
        for (j, run) in runs(row, 24).enumerate() {
            let x = sheet.left() + (j * 24) as f32 * cell_w;
            if x > clip.right() || x + 24.0 * cell_w < clip.left() {
                continue;
            }
            painter.text(pos2(x, top), egui::Align2::LEFT_TOP, run, font.clone(), ink);
        }
    }
}

/// `row` cut into pieces of `n` characters, so each piece keeps to its own cell grid however wide the font runs.
fn runs(row: &str, n: usize) -> impl Iterator<Item = String> + '_ {
    let chars: Vec<char> = row.chars().collect();
    (0..chars.len()).step_by(n).map(move |i| chars[i..(i + n).min(chars.len())].iter().collect::<String>()).collect::<Vec<_>>().into_iter()
}
