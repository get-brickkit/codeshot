//! ray.so's TriggerdevFrame: a square window on gridlines, over diagonal hatching that fades from the top and bottom edges.

use super::{Background, Decor, Geom, Look, hex};
use super::cloudflare::language;
use crate::color::Rgba;
use crate::fonts;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    st.radius = 0.0;
    st.bar = 40.0;
    st.bar_cy = 20.0;
    // Dark has no rule; light has a 1px #e5e5e5 under the header.
    st.bar_rule = (!dark).then(|| hex("#e5e5e5"));
    st.dot_r = 0.0;
    st.pad_bottom = 16.0;
    st.title_mono = true;
    st.title_size = 14.0;
    st.title_spacing = 0.0;
    st.title_x = Some(16.0);
    st.title_color = hex(if dark { "#b5b8c0" } else { "#171717" });
    // The header is #16181d over a #121317 body (light: #f8f8f8 over #f5f5f5). decorate() tints the side that
    // differs, so that no opaque layer ever covers the title or code.
    st.window = hex(if dark { "#121317" } else { "#f8f8f8" });
    st.rings = vec![];
    st.shadows = vec![];
    look.background = Background::Solid(hex(if dark { "#121317" } else { "#fafafa" }));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let (x, y, w, h) = (g.wx, g.wy, g.win_w, g.win_h);
    let geist = fonts::find("geist-mono").unwrap().face(false);
    let lang = language(g, &geist, 14.0, 16.0, 20.0, hex(if g.dark { "#5f6570" } else { "#707070" }));
    let tint = if g.dark {
        format!(r#"<rect x="{x}" y="{y}" width="{w}" height="40" {}/>"#, Rgba::hex(255, 255, 255, 0.02).fill())
    } else {
        format!(r#"<rect x="{x}" y="{}" width="{w}" height="{}" {}/>"#, y + 40.0, h - 40.0, Rgba::hex(0, 0, 0, 0.012).fill())
    };
    if !g.background {
        return Decor { under: String::new(), over: tint + &lang };
    }
    let line = hex(if g.dark { "#272a2e" } else { "#d9d7d7" }).fill();

    // .gridlines*: 1px rules at the window's edges, reaching 150px beyond (the horizontals are a fixed 1200px long).
    let mut grid = String::new();
    for ry in [y, y + h - 1.0] {
        grid.push_str(&format!(r#"<rect x="{}" y="{ry}" width="1200" height="1" {line}/>"#, x - 150.0));
    }
    for rx in [x, x + w - 1.0] {
        grid.push_str(&format!(r#"<rect x="{rx}" y="{}" width="1" height="{}" {line}/>"#, y - 150.0, h + 300.0));
    }

    // .patternTop/.patternBottom: the 64px tile over 60% of the height, masked by a circle to the farthest corner,
    // opaque to 20% of its radius and gone at 80%.
    let tile = include_str!("../../assets/rayso/triggerdev-pattern.svg");
    let tile = tile.split_once('>').and_then(|(_, r)| r.rsplit_once("</svg>")).map_or("", |(b, _)| b);
    let (ph, opacity) = (g.h * 0.6, if g.dark { 1.0 } else { 0.1 });
    let r = ((g.w / 2.0).powi(2) + ph * ph).sqrt();
    let mut under = String::from("<defs>");
    for (id, cy, top) in [("tt", 0.0, 0.0), ("tb", g.h, g.h - ph)] {
        under.push_str(&format!(
            r##"<pattern id="{id}p" patternUnits="userSpaceOnUse" x="0" y="{top}" width="64" height="64">{tile}</pattern><radialGradient id="{id}g" gradientUnits="userSpaceOnUse" cx="{}" cy="{cy}" r="{r}"><stop offset="0.2" stop-color="#fff"/><stop offset="0.8" stop-color="#000"/></radialGradient><mask id="{id}m" maskUnits="userSpaceOnUse" x="0" y="{top}" width="{}" height="{ph}"><rect x="0" y="{top}" width="{}" height="{ph}" fill="url(#{id}g)"/></mask>"##,
            g.w / 2.0, g.w, g.w
        ));
    }
    under.push_str("</defs>");
    for (id, top) in [("tt", 0.0), ("tb", g.h - ph)] {
        under.push_str(&format!(
            r##"<rect x="0" y="{top}" width="{}" height="{ph}" fill="url(#{id}p)" mask="url(#{id}m)" opacity="{opacity}"/>"##,
            g.w
        ));
    }
    Decor { under, over: grid + &tint + &lang }
}
