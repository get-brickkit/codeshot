//! ray.so's PrismaFrame: radial glows behind a glass window crossed by three diagonal stripes.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    st.radius = 12.0;
    // 1px border plus the 40px header; its last pixel is the rule.
    st.bar = 41.0;
    st.bar_cy = 21.0;
    st.pad_top = 15.0;
    st.pad_bottom = 17.0;
    st.dot_r = 0.0;
    st.title_spacing = 0.4;
    st.title_x = Some(17.0);
    st.title_color = hex(if dark { "#01d7e4" } else { "#007f8d" });
    st.window = if dark { Rgba::hex(26, 26, 26, 0.55) } else { Rgba::hex(250, 250, 247, 0.6) };
    st.bar_rule = Some(if dark { Rgba::hex(255, 255, 255, 0.08) } else { Rgba::hex(0, 0, 0, 0.06) });
    st.rings = vec![(-0.5, 1.0, if dark { Rgba::hex(255, 255, 255, 0.12) } else { Rgba::hex(0, 0, 0, 0.06) })];
    st.shadows = vec![];
    look.background = Background::Custom;
    look.decorate = Some(decorate);
    look
}

/// `radial-gradient(rx ry at cx cy, color, transparent 70%)` over the whole canvas.
fn glow(id: &str, g: &Geom, (rx, ry, cx, cy): (f32, f32, f32, f32), c: Rgba) -> String {
    format!(
        r#"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({} {}) scale({} {})"><stop offset="0" {}/><stop offset="0.7" {}/></radialGradient><rect width="{}" height="{}" fill="url(#{id})"/>"#,
        cx * g.w, cy * g.h, rx * g.w, ry * g.h, c.stop(), Rgba { a: 0.0, ..c }.stop(), g.w, g.h
    )
}

fn decorate(g: &Geom) -> Decor {
    let (w, h) = (g.w, g.h);
    let mut under = String::new();
    if g.background {
        let (from, to, glows) = if g.dark {
            ("#111111", "#0c0c0c", [Rgba::hex(255, 118, 130, 0.12), Rgba::hex(243, 74, 96, 0.26), Rgba::hex(1, 215, 228, 0.24)])
        } else {
            ("#ffffff", "#f9faf5", [Rgba::hex(255, 118, 130, 0.14), Rgba::hex(255, 118, 130, 0.24), Rgba::hex(1, 215, 228, 0.2)])
        };
        // linear-gradient(140deg): same geometry as Background::Gradient.
        let (sin, cos) = 140f32.to_radians().sin_cos();
        let half = (w * sin.abs() + h * cos.abs()) / 2.0;
        let (dx, dy) = (sin * half, -cos * half);
        under.push_str(&format!(
            r#"<linearGradient id="pbg" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" {}/><stop offset="1" {}/></linearGradient><rect width="{w}" height="{h}" fill="url(#pbg)"/>"#,
            w / 2.0 - dx, h / 2.0 - dy, w / 2.0 + dx, h / 2.0 + dy, hex(from).stop(), hex(to).stop()
        ));
        // Painted last-listed first, as CSS stacks them.
        under.push_str(&glow("p3", g, (0.45, 0.40, 1.0, 0.0), glows[0]));
        under.push_str(&glow("p2", g, (0.55, 0.50, 1.0, 1.0), glows[1]));
        under.push_str(&glow("p1", g, (0.60, 0.55, 0.0, 1.0), glows[2]));
    } else {
        // .noBackground raises the window to 95% opacity; the translucent window fill goes over this.
        let c = if g.dark { Rgba::hex(18, 18, 18, 0.95) } else { Rgba::hex(255, 255, 255, 0.95) };
        under.push_str(&format!(r#"<rect x="{}" y="{}" width="{}" height="{}" rx="12" {}/>"#, g.wx, g.wy, g.win_w, g.win_h, c.fill()));
    }

    // .window:before: a 45deg gradient of hard-edged stripes, clipped to the window.
    let stripes = if g.dark {
        [Rgba::hex(1, 215, 228, 0.2), Rgba::hex(212, 135, 0, 0.24), Rgba::hex(208, 35, 68, 0.24)]
    } else {
        [Rgba::hex(1, 215, 228, 0.18), Rgba::hex(243, 195, 6, 0.2), Rgba::hex(255, 118, 130, 0.24)]
    };
    let half = (g.win_w + g.win_h) / 2f32.sqrt() / 2.0;
    let (dx, dy) = (half * 45f32.to_radians().sin(), -half * 45f32.to_radians().cos());
    let (cx, cy) = (g.wx + g.win_w / 2.0, g.wy + g.win_h / 2.0);
    let mut stops = String::new();
    for (i, c) in stripes.iter().enumerate() {
        let (a, b) = (0.62 + i as f32 * 0.11, 0.73 + i as f32 * 0.11);
        stops.push_str(&format!(r#"<stop offset="{a}" {}/><stop offset="{b}" {}/>"#, c.stop(), c.stop()));
    }
    let clear = Rgba::hex(0, 0, 0, 0.0).stop();
    let header = if g.dark { Rgba::hex(255, 255, 255, 0.04) } else { Rgba::hex(0, 0, 0, 0.025) };
    let over = format!(
        r#"<clipPath id="pw"><rect x="{x}" y="{y}" width="{ww}" height="{wh}" rx="12"/></clipPath><linearGradient id="ps" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0.62" {clear}/>{stops}<stop offset="0.95" {clear}/></linearGradient><g clip-path="url(#pw)"><rect x="{x}" y="{y}" width="{ww}" height="{wh}" fill="url(#ps)"/><rect x="{x}" y="{y}" width="{ww}" height="40" {}/></g>"#,
        cx - dx, cy - dy, cx + dx, cy + dy, header.fill(),
        x = g.wx, y = g.wy, ww = g.win_w, wh = g.win_h
    );
    Decor { under, over }
}
