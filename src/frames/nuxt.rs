//! ray.so's NuxtFrame: a #0b0c11 window, three gradient hairline borders and two green glows over a faint star field.

use super::{Background, Decor, Geom, Look, hex, image};
use crate::color::Rgba;
use crate::theme::Theme;
use std::fmt::Write;

const STARS: &[u8] = include_bytes!("../../assets/rayso/stars.svg");
const GREEN: &str = "#00dc82";

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 10.0;
    s.bar = 0.0;
    s.dot_r = 0.0;
    s.show_title = false;
    // .line:not(.highlighted-line) when a line is highlighted.
    s.dim_others = Some(if dark { 0.35 } else { 0.4 });
    // Editor padding of 16px inside the window's 1px transparent border.
    s.pad_top = 17.0;
    s.pad_x = 17.0;
    s.pad_bottom = 17.0;
    // The window fill depends on whether the background is on, so decorate draws it.
    s.window = Rgba::hex(0, 0, 0, 0.0);
    s.rings.clear();
    s.shadows.clear();
    s.line_number = Some(hex(if dark { "#8b949e" } else { "#78909c" }));
    s.highlight_bg = if dark { Rgba::hex(25, 30, 35, 0.7) } else { Rgba::hex(224, 242, 232, 0.9) };
    // .highlighted-line:after is hidden.
    s.highlight_bar = Rgba::hex(0, 0, 0, 0.0);
    look.background = Background::Custom;
    look.decorate = Some(decorate);
    look
}

/// CSS `linear-gradient(angle, ...)` over a box, as a userSpaceOnUse gradient.
fn gradient(id: &str, (x, y, w, h): (f32, f32, f32, f32), angle: f32, stops: &[(f32, &str, f32)]) -> String {
    let (sin, cos) = angle.to_radians().sin_cos();
    let half = (w * sin.abs() + h * cos.abs()) / 2.0;
    let (cx, cy, dx, dy) = (x + w / 2.0, y + h / 2.0, sin * half, -cos * half);
    let mut s = format!(
        r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}">"#,
        cx - dx, cy - dy, cx + dx, cy + dy
    );
    for (offset, color, opacity) in stops {
        let _ = write!(s, r#"<stop offset="{offset}" stop-color="{color}" stop-opacity="{opacity}"/>"#);
    }
    s + "</linearGradient>"
}

fn decorate(g: &Geom) -> Decor {
    let mut under = String::new();
    let mut over = String::new();
    let stars_opacity = if g.dark { 0.15 } else { 0.03 };
    if g.background {
        if g.dark {
            let _ = write!(under, r##"<rect width="{}" height="{}" fill="#0b0c11"/>"##, g.w, g.h);
        } else {
            let _ = write!(
                under,
                "<defs>{}</defs><rect width=\"{}\" height=\"{}\" fill=\"url(#bg)\"/>",
                gradient("bg", (0.0, 0.0, g.w, g.h), 140.0, &[(0.0, "#f8faf9", 1.0), (1.0, "#f0f9f4", 1.0)]),
                g.w,
                g.h
            );
        }
        under.push_str(&image(STARS, "image/svg+xml", 0.0, 0.0, g.w, g.h, &format!(r#"preserveAspectRatio="xMidYMid slice" opacity="{stars_opacity}""#)));
    }
    // --nuxt-background: opaque dark window with a background, translucent without; none in light mode.
    let window = match (g.dark, g.background) {
        (true, true) => Some(hex("#0b0c11")),
        (true, false) => Some(Rgba::hex(11, 12, 17, 0.95)),
        (false, true) => None,
        (false, false) => Some(Rgba::hex(248, 250, 249, 0.95)),
    };
    if let Some(c) = window {
        let _ = write!(under, r#"<rect x="{}" y="{}" width="{}" height="{}" rx="10" {}/>"#, g.wx, g.wy, g.win_w, g.win_h, c.fill());
    }

    if g.dark && g.background {
        // .window:before/:after, 250x180 boxes placed 200px outside the padding box, blurred by 60px.
        let (pl, pt, pr, pb) = (g.wx + 1.0, g.wy + 1.0, g.wx + g.win_w - 1.0, g.wy + g.win_h - 1.0);
        over.push_str(r#"<defs><filter id="glow" x="-100%" y="-100%" width="300%" height="300%"><feGaussianBlur stdDeviation="60"/></filter>"#);
        for (i, (x, y)) in [(pl - 200.0, pt - 200.0), (pr + 200.0 - 250.0, pb + 200.0 - 180.0)].into_iter().enumerate() {
            // radial-gradient(ellipse) reaches the farthest corner: the half sizes times sqrt 2.
            let _ = write!(
                over,
                r#"<radialGradient id="glow{i}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({} {}) scale({} {})"><stop offset="0" stop-color="{GREEN}" stop-opacity="0.6"/><stop offset="0.7" stop-color="{GREEN}" stop-opacity="0"/></radialGradient>"#,
                x + 125.0, y + 90.0, 125.0 * 2f32.sqrt(), 90.0 * 2f32.sqrt()
            );
        }
        over.push_str("</defs>");
        for (i, (x, y)) in [(pl - 200.0, pt - 200.0), (pr + 200.0 - 250.0, pb + 200.0 - 180.0)].into_iter().enumerate() {
            let _ = write!(over, r#"<rect x="{x}" y="{y}" width="250" height="180" fill="url(#glow{i})" filter="url(#glow)"/>"#);
        }
    }

    // [data-frameborder]: three 1px gradient rings at 0, 7 and 13px outside the window.
    let rings = [(0.0, 10.0, 1.0, [0.0, 0.08, 0.2, 0.8, 0.92, 1.0]), (7.0, 18.0, 0.5, [0.0, 0.1, 0.26, 0.74, 0.9, 1.0]), (13.0, 25.0, 0.25, [0.0, 0.12, 0.28, 0.72, 0.88, 1.0])];
    for (i, (out, r, opacity, o)) in rings.into_iter().enumerate() {
        let (x, y, w, h) = (g.wx - out, g.wy - out, g.win_w + 2.0 * out, g.win_h + 2.0 * out);
        let stops = [(o[0], 1.0), (o[1], 1.0), (o[2], 0.0), (o[3], 0.0), (o[4], 1.0), (o[5], 1.0)].map(|(t, a)| (t, GREEN, a));
        let _ = write!(
            over,
            r#"<defs>{}</defs><rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="none" stroke="url(#fb{i})" stroke-width="1" stroke-opacity="{opacity}"/>"#,
            gradient(&format!("fb{i}"), (x, y, w, h), 135.0, &stops),
            x + 0.5, y + 0.5, w - 1.0, h - 1.0, r - 0.5
        );
    }
    Decor { under, over }
}
