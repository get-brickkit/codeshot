//! ray.so's vercel frame: VercelFrame.module.css. No window chrome, only grid lines and corner brackets.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 0.0;
    s.bar = 0.0;
    s.dot_r = 0.0;
    s.window = Rgba::hex(0, 0, 0, 0.0);
    s.rings.clear();
    s.shadows.clear();
    s.pad_top = 16.0;
    s.pad_x = 16.0;
    s.pad_bottom = 16.0;
    look.background = Background::Solid(if dark { Rgba::hex(0, 0, 0, 1.0) } else { Rgba::hex(255, 255, 255, 1.0) });
    look.decorate = Some(grid);
    look
}

fn grid(g: &Geom) -> Decor {
    // Grid lines and brackets are data-grid, which the no-background frame hides.
    if !g.background {
        return Decor::default();
    }
    let (line, bracket) = if g.dark { (hex("#1a1a1a"), hex("#515356")) } else { (hex("#ebebeb"), hex("#a8a8a8")) };
    let (x, y, w, h) = (g.wx, g.wy, g.win_w, g.win_h);
    // .gridlinesHorizontal spans left -150px, 1200px wide; .gridlinesVertical spans top -150px, height + 300px.
    let mut s = String::new();
    for ly in [y, y + h - 1.0] {
        s += &format!(r#"<rect x="{}" y="{ly}" width="1200" height="1" {}/>"#, x - 150.0, line.fill());
    }
    for lx in [x, x + w - 1.0] {
        s += &format!(r#"<rect x="{lx}" y="{}" width="1" height="{}" {}/>"#, y - 150.0, h + 300.0, line.fill());
    }
    // .bracketLeft/.bracketRight: a 25px cross centered on the window's top-left and bottom-right corners.
    for (cx, cy) in [(x, y), (x + w - 1.0, y + h - 1.0)] {
        s += &format!(
            r#"<rect x="{}" y="{cy}" width="25" height="1" {f}/><rect x="{cx}" y="{}" width="1" height="25" {f}/>"#,
            cx - 12.0,
            cy - 12.0,
            f = bracket.fill()
        );
    }
    Decor { under: s, over: String::new() }
}
