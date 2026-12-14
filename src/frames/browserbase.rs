//! ray.so's BrowserbaseFrame: a square window with a hairline border over a black grid.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;
use std::fmt::Write;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 0.0;
    // .header: 30px with 10px above, inside the window's 1px border.
    s.bar = 31.0;
    s.bar_cy = 21.0;
    s.dot_x = 24.0;
    s.title_mono = true;
    s.title_size = 14.0;
    s.title_spacing = 0.0;
    s.title_color = if dark { Rgba::hex(255, 255, 255, 0.6) } else { Rgba::hex(0, 0, 0, 0.6) };
    s.pad_x = 17.0;
    s.pad_bottom = 16.0;
    s.window = hex(if dark { "#0f0f0f" } else { "#ffffff" });
    s.rings = vec![(-0.5, 1.0, if dark { Rgba::hex(197, 211, 232, 0.16) } else { Rgba::hex(70, 99, 159, 0.24) })];
    s.shadows.clear();
    look.background = Background::Solid(hex(if dark { "#000000" } else { "#f8fafc" }));
    look.decorate = Some(grid);
    look
}

fn grid(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    let c = if g.dark { Rgba::hex(197, 211, 232, 0.12) } else { Rgba::hex(70, 99, 159, 0.08) };
    let mut under = String::new();
    for i in 1..8 {
        let _ = write!(under, r#"<rect x="{}" y="0" width="1" height="{}" {}/>"#, g.w * i as f32 / 8.0, g.h, c.fill());
    }
    for i in 1..4 {
        let _ = write!(under, r#"<rect x="0" y="{}" width="{}" height="1" {}/>"#, g.h * i as f32 / 4.0, g.w, c.fill());
    }
    Decor { under, over: String::new() }
}
