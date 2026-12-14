//! ray.so's Auth0Frame: a shell holding a toolbar and an inset editor window, on a purple-blue
//! gradient with faint grid lines running out from the shell's edges.

use super::{Background, Label, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;
use std::fmt::Write;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    st.radius = 14.0;
    // .shell padding 4px + .toolbar (4px top, 24px row, 8px bottom); the editor window follows.
    st.bar = 40.0;
    st.bar_cy = 20.0;
    st.dot_r = 6.0;
    st.dot_x = 20.0 + 6.0;
    st.dot_step = 12.0 + 8.0;
    // .badge starts after the 60px controls column and the 8px gap.
    st.title_x = Some(4.0 + 16.0 + 60.0 + 8.0);
    st.title_size = 16.0;
    st.title_spacing = 0.0;
    st.pad_top = 16.0;
    st.pad_x = 4.0 + 16.0;
    st.pad_bottom = 4.0 + 16.0;
    // The shell and the inner window are drawn by `decorate`, in that order, under the code.
    st.window = Rgba::hex(0, 0, 0, 0.0);
    st.shadows.clear();
    if dark {
        st.dot_color = hex("#373737");
        st.title_color = hex("#dedede");
        st.line_number = Some(hex("#636d83"));
        st.rings.clear();
    } else {
        st.dot_color = hex("#9e9e9e");
        st.title_color = hex("#2a2c36");
        st.line_number = Some(hex("#9aa4bd"));
        // --shell-shadow
        st.rings = vec![(0.5, 1.0, Rgba::hex(124, 92, 224, 0.1))];
        st.shadows = vec![(12.0, 30.0, 0.0, Rgba::hex(46, 52, 89, 0.1))];
        st.shadows_without_background = true;
    }
    look.background = Background::Custom;
    // .runtime: 12px, right-aligned in the toolbar's last column, 20px plus the shell's 4px in from the edge.
    look.style.label = Some(Label { font: None, size: 12.0, inset: 24.0, cy: 20.0, color: hex(if dark { "#727272" } else { "#7a8092" }) });
    look.decorate = Some(decorate);
    look
}

/// A CSS gradient line at `deg` across a w x h box, as SVG attributes.
fn gradient_line(w: f32, h: f32, deg: f32) -> String {
    let (sin, cos) = deg.to_radians().sin_cos();
    let half = (w * sin.abs() + h * cos.abs()) / 2.0;
    let (cx, cy) = (w / 2.0, h / 2.0);
    format!(r#"x1="{}" y1="{}" x2="{}" y2="{}""#, cx - sin * half, cy + cos * half, cx + sin * half, cy - cos * half)
}

fn decorate(g: &Geom) -> Decor {
    let mut under = String::new();
    if g.background {
        let (a, b, c) = if g.dark {
            ((hex("#191919"), 0.3), (hex("#4612a7"), 0.6), (hex("#375aed"), 1.0))
        } else {
            ((hex("#f7f6ff"), 0.08), (hex("#efe8ff"), 0.48), (hex("#e5eeff"), 1.0))
        };
        // linear-gradient(215deg, ...); the first stop's color fills up to its offset.
        let _ = write!(
            under,
            r#"<defs><linearGradient id="a0-bg" gradientUnits="userSpaceOnUse" {}>"#,
            gradient_line(g.w, g.h, 215.0)
        );
        for (col, at) in [(a.0, 0.0), a, b, c] {
            let _ = write!(under, r#"<stop offset="{at}" {}/>"#, col.stop());
        }
        under.push_str(r#"</linearGradient></defs>"#);
        let _ = write!(under, r#"<rect width="{}" height="{}" fill="url(#a0-bg)"/>"#, g.w, g.h);

        // 1px lines along the shell's edges, running 3rem past it and fading over those 3rem.
        let line = if g.dark { Rgba::hex(255, 255, 255, 0.12) } else { Rgba::hex(42, 44, 54, 0.12) };
        let clear = Rgba { a: 0.0, ..line };
        let (hl, vl) = (g.win_w + 96.0, g.win_h + 96.0);
        let fade = |id: &str, len: f32, vertical: bool| {
            let (x2, y2) = if vertical { (0, 1) } else { (1, 0) };
            let k = 48.0 / len;
            format!(
                r#"<linearGradient id="{id}" x1="0" y1="0" x2="{x2}" y2="{y2}"><stop offset="0" {}/><stop offset="{k}" {}/><stop offset="{}" {}/><stop offset="1" {}/></linearGradient>"#,
                clear.stop(), line.stop(), 1.0 - k, line.stop(), clear.stop()
            )
        };
        let _ = write!(under, "<defs>{}{}</defs>", fade("a0-h", hl, false), fade("a0-v", vl, true));
        for y in [g.wy - 1.0, g.wy + g.win_h] {
            let _ = write!(under, r#"<rect x="{}" y="{y}" width="{hl}" height="1" fill="url(#a0-h)"/>"#, g.wx - 48.0);
        }
        for x in [g.wx - 1.0, g.wx + g.win_w] {
            let _ = write!(under, r#"<rect x="{x}" y="{}" width="1" height="{vl}" fill="url(#a0-v)"/>"#, g.wy - 48.0);
        }
    }

    let (shell, base, ring, top, rest) = if g.dark {
        (hex("#111217"), hex("#171717"), Rgba::hex(255, 255, 255, 0.1), Rgba::hex(255, 255, 255, 0.025), Rgba::hex(255, 255, 255, 0.0))
    } else {
        (Rgba::hex(255, 255, 255, 0.78), hex("#fff"), Rgba::hex(124, 92, 224, 0.1), Rgba::hex(255, 255, 255, 1.0), Rgba::hex(245, 243, 241, 0.5))
    };
    let (x, y, w, h) = (g.wx + 4.0, g.wy + 40.0, g.win_w - 8.0, g.win_h - 44.0);
    let _ = write!(
        under,
        r#"<rect x="{}" y="{}" width="{}" height="{}" rx="14" {}/><defs><linearGradient id="a0-win" x1="0" y1="0" x2="0" y2="1"><stop offset="0" {}/><stop offset=".15" {}/><stop offset="1" {}/></linearGradient></defs><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="10" {}/><rect x="{x}" y="{y}" width="{w}" height="{h}" rx="10" fill="url(#a0-win)"/><rect x="{}" y="{}" width="{}" height="{}" rx="10.5" fill="none" stroke-width="1" {}/>"#,
        g.wx, g.wy, g.win_w, g.win_h, shell.fill(), top.stop(), rest.stop(), rest.stop(), base.fill(),
        x - 0.5, y - 0.5, w + 1.0, h + 1.0, ring.stroke()
    );
    Decor { under, over: String::new() }
}
