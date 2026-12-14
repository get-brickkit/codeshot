//! ray.so's CloudflareFrame: a square window with a ruled file-name header, framed by gridlines that run past it.

use super::{Background, Label, Decor, Geom, Look, hex};
use crate::color::Rgba;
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
    look.style.label = Some(Label { font: Some("ibm-plex-mono"), size: 14.0, inset: 16.0, cy: 20.0, color: hex(if dark { "#737373" } else { "oklch(70.8% 0 0)" }) });
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let (body, bar, line) = if g.dark { ("#0c0c0c", "#0f0f0f", "#262626") } else { ("#ffffff", "#fafafa", "#e5e5e5") };
    let under = format!(
        r#"<rect x="{0}" y="{1}" width="{2}" height="{3}" fill="{body}"/><rect x="{0}" y="{1}" width="{2}" height="40" fill="{bar}"/>"#,
        g.wx, g.wy, g.win_w, g.win_h
    );
    let mut over = String::new();
    if g.background {
        // .gridlinesHorizontal/.gridlinesVertical: 1200px wide lines and lines 150px taller than the window each way.
        // ray.so caps the window's width, so 1200px always reaches past it; ours grows with the code, so the
        // lines also run 150px past a wider window's right edge.
        let len = 1200.0f32.max(g.win_w + 300.0);
        for y in [g.wy, g.wy + g.win_h - 1.0] {
            let _ = write!(over, r#"<rect x="{}" y="{y}" width="{len}" height="1" fill="{line}"/>"#, g.wx - 150.0);
        }
        for x in [g.wx, g.wx + g.win_w - 1.0] {
            let _ = write!(over, r#"<rect x="{x}" y="{}" width="1" height="{}" fill="{line}"/>"#, g.wy - 150.0, g.win_h + 300.0);
        }
    }
    Decor { under, over }
}
