//! ray.so's ClerkFrame: a #111 tray holding a lighter code card, over a dotted pattern fading up from the bottom.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let (frame, tray, card, line_number) = if dark { ("#222222", "#111111", "#191919", "#484848") } else { ("#f9f9f9", "#f8f8f8", "#ffffff", "#c9c9c9") };
    let black = |a: f32| Rgba::hex(0, 0, 0, a);
    let st = &mut look.style;
    st.radius = 8.0;
    st.bar = 0.0;
    st.dot_r = 0.0;
    st.shadows_without_background = true;
    // .window padding 3px plus the editor's own, measured against ray.so.
    st.pad_x = 19.0;
    st.pad_top = 17.0;
    st.pad_bottom = 19.0;
    st.window = hex(card);
    st.line_number = Some(hex(line_number));
    // The tray is a 3px frame drawn inside the window edge, so the card's own radius is 5.
    st.rings = if dark {
        vec![(3.0, 6.0, black(0.08)), (0.5, 1.0, black(0.35)), (-1.5, 3.0, hex(tray))]
    } else {
        vec![(4.0, 8.0, black(0.02)), (0.5, 1.0, black(0.04)), (-1.5, 3.0, hex(tray))]
    };
    st.shadows = if dark {
        vec![(72.0, 29.0, 0.0, black(0.02)), (41.0, 24.0, 0.0, black(0.07)), (18.0, 18.0, 0.0, black(0.11)), (5.0, 10.0, 0.0, black(0.13))]
    } else {
        vec![(72.0, 29.0, 0.0, black(0.01)), (41.0, 24.0, 0.0, black(0.02)), (18.0, 18.0, 0.0, black(0.04)), (5.0, 10.0, 0.0, black(0.04))]
    };
    look.background = Background::Solid(hex(frame));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    // The asset is a pattern-only <svg>: lift its <defs> and tile it ourselves, since an <image> has no size to stretch.
    let asset = include_str!("../../assets/rayso/clerk-pattern.svg");
    let defs = asset.split_once("<defs>").and_then(|(_, r)| r.split_once("</defs>")).map_or("", |(d, _)| d);
    // .pattern: 128px tall, 32px wider than the canvas each side, faded by an ellipse from the bottom center.
    let (x, y, w) = (-32.0, g.h - 128.0, g.w + 64.0);
    let opacity = if g.dark { 1.0 } else { 0.2 };
    let under = format!(
        r##"<defs>{defs}<radialGradient id="cfade" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({} {}) scale({} 128)"><stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#000"/></radialGradient><mask id="cm" maskUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="128"><rect x="{x}" y="{y}" width="{w}" height="128" fill="url(#cfade)"/></mask></defs><g mask="url(#cm)" opacity="{opacity}"><rect x="{x}" y="{y}" width="{w}" height="128" fill="url(#clerk-pattern-3)"/></g>"##,
        g.w / 2.0, g.h, w / 2.0
    );
    Decor { under, over: String::new() }
}
