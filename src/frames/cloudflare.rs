//! ray.so's CloudflareFrame: a square window with a ruled file-name header, framed by gridlines that run past it.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::fonts::{self, Face};
use crate::theme::Theme;
use std::fmt::Write;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 0.0;
    s.bar = 40.0;
    s.bar_cy = 20.0;
    s.bar_rule = Some(hex(if dark { "#262626" } else { "#e5e5e5" }));
    s.dot_r = 0.0;
    s.title_mono = true;
    s.title_size = 14.0;
    s.title_spacing = 0.0;
    s.title_color = hex(if dark { "#ededed" } else { "oklch(14.5% 0 0)" });
    s.title_x = Some(16.0);
    s.pad_bottom = 16.0;
    // The header has its own fill, so decorate paints the window.
    s.window = Rgba::hex(0, 0, 0, 0.0);
    s.rings.clear();
    s.shadows.clear();
    look.background = Background::Solid(hex(if dark { "#0c0c0c" } else { "#f5f5f5" }));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let (body, bar, line) = if g.dark { ("#0c0c0c", "#0f0f0f", "#262626") } else { ("#ffffff", "#fafafa", "#e5e5e5") };
    let under = format!(
        r#"<rect x="{0}" y="{1}" width="{2}" height="{3}" fill="{body}"/><rect x="{0}" y="{1}" width="{2}" height="40" fill="{bar}"/>"#,
        g.wx, g.wy, g.win_w, g.win_h
    );
    let plex = fonts::find("ibm-plex-mono").unwrap().face(false);
    let mut over = language(g, &plex, 14.0, 16.0, 20.0, hex(if g.dark { "#737373" } else { "oklch(70.8% 0 0)" }));
    if g.background {
        // .gridlinesHorizontal/.gridlinesVertical: 1200px wide lines and lines 150px taller than the window each way.
        for y in [g.wy, g.wy + g.win_h - 1.0] {
            let _ = write!(over, r#"<rect x="{}" y="{y}" width="1200" height="1" fill="{line}"/>"#, g.wx - 150.0);
        }
        for x in [g.wx, g.wx + g.win_w - 1.0] {
            let _ = write!(over, r#"<rect x="{x}" y="{}" width="1" height="{}" fill="{line}"/>"#, g.wy - 150.0, g.win_h + 300.0);
        }
    }
    Decor { under, over }
}

/// The language name in a header's right corner, `inset` from the window's right edge and centered on `cy` below its top,
/// as the titles are. Shared by the frames whose header ends in a `.language`.
pub(super) fn language(g: &Geom, face: &Face, size: f32, inset: f32, cy: f32, color: Rgba) -> String {
    let mut d = String::new();
    let x = g.wx + g.win_w - inset - fonts::width(face, g.language, size, 0.0);
    fonts::text(&mut d, face, g.language, x, g.wy + cy + fonts::metrics(face, size).cap_height / 2.0, size, 0.0);
    format!(r#"<path d="{d}" {}/>"#, color.fill())
}
