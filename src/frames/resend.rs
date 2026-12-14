//! ray.so's ResendFrame: a frosted window with a header rule over Resend's pattern.

use super::{Background, Decor, Geom, Look, hex, image};
use super::cloudflare::language;
use crate::color::Rgba;
use crate::fonts::INTER;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let border = Rgba::hex(61, 61, 61, 0.13);
    let st = &mut look.style;
    st.radius = 8.0;
    // .window's 0.5px border plus the 40px header, whose last pixel is the rule.
    st.bar = 40.5;
    st.bar_cy = 20.0;
    st.bar_rule = Some(border);
    st.dot_r = 0.0;
    st.title_x = Some(16.5);
    st.title_size = 14.0;
    st.title_spacing = 0.0;
    st.title_color = if dark { hex("#fafafa") } else { Rgba::hex(0, 0, 0, 1.0) };
    st.pad_bottom = 16.5;
    st.window = if dark { Rgba::hex(0, 0, 0, 0.88) } else { Rgba::hex(255, 255, 255, 0.72) };
    st.rings = vec![(-0.25, 0.5, border)];
    st.shadows = vec![];
    look.background = Background::Custom;
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    let over = language(g, &INTER, 14.0, 16.5, 20.0, hex("#898989"));
    if !g.background {
        return Decor { under: String::new(), over };
    }
    // background-size: cover, centered.
    let bytes: &[u8] = if g.dark {
        include_bytes!("../../assets/rayso/resend-resend-pattern-dark.webp")
    } else {
        include_bytes!("../../assets/rayso/resend-resend-pattern-light.webp")
    };
    let under = image(bytes, "image/webp", 0.0, 0.0, g.w, g.h, r#"preserveAspectRatio="xMidYMid slice""#);
    Decor { under, over }
}
