//! ray.so's ElevenLabsFrame: a hairline grid and a circumscribed circle around a transparent window.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    st.radius = 24.0;
    st.bar = 0.0;
    st.dot_r = 0.0;
    st.pad_bottom = 16.0;
    st.window = Rgba::hex(0, 0, 0, 0.0);
    st.rings = vec![];
    st.shadows = vec![];
    look.background = Background::Solid(hex(if dark { "#111111" } else { "#ffffff" }));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    // Without a background ray.so hides the grid and dots, and the unset --border-color drops the border and circle.
    if !g.background {
        return Decor::default();
    }
    let (line, dot) = if g.dark { (hex("#353535"), "#ffffff") } else { (hex("#e5e7eb"), "#000000") };
    let (x, y, w, h) = (g.wx, g.wy, g.win_w, g.win_h);
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let stroke = line.stroke();
    let fill = line.fill();

    // .gridline*: 1px rules, 150px past the window on the start side; the horizontals are a fixed 1200px long.
    let mut grid = String::new();
    for ry in [y, cy - 0.5, y + h - 1.0] {
        grid.push_str(&format!(r#"<rect x="{}" y="{ry}" width="1200" height="1" {fill}/>"#, x - 150.0));
    }
    for rx in [x, cx - 0.5, x + w - 1.0] {
        grid.push_str(&format!(r#"<rect x="{rx}" y="{}" width="1" height="{}" {fill}/>"#, y - 150.0, h + 300.0));
    }
    // .gridlineCorner*: 200px diagonals leaving each corner, rotated about the box corner next to the window.
    for (bx, by, ox, oy, deg) in [
        (x, y - 200.0, x + 1.0, y, -45.0),
        (x + w - 1.0, y - 200.0, x + w - 1.0, y, 45.0),
        (x + w - 1.0, y + h, x + w - 1.0, y + h, -45.0),
        (x, y + h, x + 1.0, y + h, 45.0),
    ] {
        grid.push_str(&format!(r#"<rect x="{bx}" y="{by}" width="1" height="200" {fill} transform="rotate({deg} {ox} {oy})"/>"#));
    }
    // The window's own box (an opaque editor) hides all of it, so clip to the outside of the rounded rect.
    let (r, w2, h2) = (24.0, g.w, g.h);
    let under = format!(
        r#"<clipPath id="eout"><path clip-rule="evenodd" d="M0 0H{w2}V{h2}H0Z M{} {y}H{}A{r} {r} 0 0 1 {} {}V{}A{r} {r} 0 0 1 {} {}H{}A{r} {r} 0 0 1 {x} {}V{}A{r} {r} 0 0 1 {} {y}Z"/></clipPath><g clip-path="url(#eout)">{grid}<circle cx="{cx}" cy="{cy}" r="{}" fill="none" stroke-width="1" {stroke}/></g>"#,
        x + r, x + w - r, x + w, y + r, y + h - r, x + w - r, y + h, x + r, y + h - r, y + r, x + r,
        (w * w + h * h).sqrt() / 2.0 - 0.5
    );
    let border = format!(
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="23.5" fill="none" {stroke}/>"#,
        x + 0.5, y + 0.5, w - 1.0, h - 1.0
    );
    let dots: String = [(x - 1.0, y - 1.0), (x + w - 2.0, y - 1.0), (x - 1.0, y + h - 2.0), (x + w - 2.0, y + h - 2.0)]
        .iter()
        .map(|(dx, dy)| format!(r#"<rect x="{dx}" y="{dy}" width="3" height="3" fill="{dot}"/>"#))
        .collect();
    Decor { under, over: border + &dots }
}
