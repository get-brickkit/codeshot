//! ray.so's E2bFrame: a flat dark window with a thin header, on black with E2B's orange rock pattern.

use super::{Background, Decor, Geom, Look, hex, image};
use super::cloudflare::language;
use crate::color::Rgba;
use crate::fonts::INTER;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    st.radius = 8.0;
    // .window: a 0.5px border around a 40px header whose 1px bottom border is the rule.
    st.bar = 0.5 + 40.0;
    st.bar_cy = 0.5 + 20.0;
    st.bar_rule = Some(hex("#1f1f1f"));
    st.dot_r = 0.0;
    st.title_x = Some(0.5 + 16.0);
    st.title_color = hex("#f4f4f4");
    st.title_size = 14.0;
    st.title_spacing = 0.0;
    st.pad_top = 16.0;
    st.pad_x = 0.5 + 16.0;
    st.pad_bottom = 16.0 + 0.5;
    st.window = hex("#0a0a0a");
    st.rings = vec![(-0.25, 0.5, hex("#1f1f1f"))];
    st.shadows.clear();
    // globals.css --line-number
    st.line_number = Some(if dark { Rgba::hex(255, 255, 255, 0.2) } else { Rgba::hex(0, 0, 0, 0.2) });
    look.background = Background::Solid(hex("#000"));
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let over = language(g, &INTER, 14.0, 0.5 + 16.0, 0.5 + 20.0, hex("#8a8a8a"));
    if !g.background {
        return Decor { under: String::new(), over };
    }
    // .background: 960px wide (2px per pattern pixel), centered, from the top; black beyond.
    let rocks = image(include_bytes!("../../assets/rayso/e2b-rocks.svg"), "image/svg+xml", (g.w - 960.0) / 2.0, 0.0, 960.0, 540.0, "");
    Decor { under: rocks, over }
}
