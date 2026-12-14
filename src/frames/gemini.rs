//! ray.so's GeminiFrame: a 26px rounded window with a darkened tab header, over a star field.

use super::{Background, Decor, Geom, Look, hex, image};
use crate::color::Rgba;
use crate::theme::Theme;

fn color(dark: bool) -> Rgba {
    hex(if dark { "#5c9ec7" } else { "#1867d2" })
}

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 26.0;
    s.bar = 40.0;
    s.bar_cy = 20.0;
    s.dot_r = 0.0;
    s.title_color = color(dark);
    s.title_x = Some(16.0);
    s.title_spacing = 0.4;
    s.shadows_without_background = true;
    s.pad_bottom = 17.0;
    // The header darkens the window fill, so decorate paints both.
    s.window = Rgba::hex(0, 0, 0, 0.0);
    s.rings.clear();
    s.shadows = vec![(4.0, 24.0, 0.0, Rgba::hex(0, 0, 0, if dark { 0.4 } else { 0.08 }))];
    // Light mode keeps the dark background and stars.
    look.background = Background::Solid(hex("#0e1016"));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let mut under = String::new();
    if g.background {
        under.push_str(&image(include_bytes!("../../assets/rayso/stars.svg"), "image/svg+xml", 0.0, 0.0, g.w, g.h, r#"preserveAspectRatio="xMidYMid slice" opacity="0.8""#));
    }
    let window = match (g.dark, g.background) {
        (true, _) => hex("#16181d"),
        (false, true) => Rgba::hex(255, 255, 255, 0.9),
        (false, false) => hex("#ffffff"),
    };
    let header = Rgba::hex(0, 0, 0, if g.dark { 0.2 } else { 0.03 });
    let (x, y, w, r) = (g.wx, g.wy, g.win_w, 26.0);
    under.push_str(&format!(
        r#"<rect x="{x}" y="{y}" width="{w}" height="{}" rx="{r}" {}/><path d="M{x} {}V{}A{r} {r} 0 0 1 {} {y}H{}A{r} {r} 0 0 1 {} {}V{}Z" {}/>"#,
        g.win_h,
        window.fill(),
        y + 40.0,
        y + r,
        x + r,
        x + w - r,
        x + w,
        y + r,
        y + 40.0,
        header.fill()
    ));
    // .fileName:before: a 2px line, rounded on top, as wide as the title (the sizer's trailing space collapses).
    let mut over = String::new();
    if let Some(t) = &g.title {
        let (x, w, b) = (t.x, t.w, g.wy + 40.0);
        over = format!(r#"<path d="M{x} {b}A2 2 0 0 1 {} {}H{}A2 2 0 0 1 {} {b}Z" {}/>"#, x + 2.0, b - 2.0, x + w - 2.0, x + w, color(g.dark).fill());
    }
    Decor { under, over }
}
