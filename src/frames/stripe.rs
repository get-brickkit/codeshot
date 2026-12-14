//! ray.so's StripeFrame: a navy window over dashed gridlines and Stripe's skewed white band with its colored bars.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;
use std::fmt::Write;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 8.0;
    s.bar = 0.0;
    s.dot_r = 0.0;
    s.title_x = Some(0.0);
    // Editor padding of 16px inside the window's 1px border.
    s.pad_top = 17.0;
    s.pad_x = 17.0;
    s.pad_bottom = 17.0;
    // The window's fill and border come from variables only the background-on frame defines, so decorate paints them.
    s.window = Rgba::hex(0, 0, 0, 0.0);
    s.rings.clear();
    s.shadows = vec![(50.0, 100.0, -20.0, Rgba::hex(50, 50, 93, 0.25)), (30.0, 60.0, -30.0, Rgba::hex(0, 0, 0, 0.3))];
    s.line_number = Some(hex("#55718d"));
    // The CSS has no light-mode rules, so both modes look the same.
    look.background = Background::Solid(hex("#0a2540"));
    look.decorate = Some(decorate);
    look
}

/// .backgroundGridline x5: solid at both edges of the window's width, dashed at 25, 50 and 75%.
fn gridlines(out: &mut String, x0: f32, width: f32, y: f32, height: f32, color: Rgba) {
    for (i, f) in [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().enumerate() {
        let x = if i == 4 { x0 + width - 1.0 } else { x0 + width * f };
        let dash = if i == 0 || i == 4 { "" } else { r#" stroke-dasharray="3 3""# };
        let _ = write!(out, r#"<path d="M{} {y}v{height}" fill="none" stroke-width="1" {}{dash}/>"#, x + 0.5, color.stroke());
    }
}

fn decorate(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    let mut under = String::new();
    let (k, tilt) = (0.6 * g.h, (-6f32).to_radians().tan());
    // .stripe is skewY(-6deg) about its top right corner; local x is measured from the frame's right edge.
    let _ = write!(
        under,
        r#"<g transform="translate({} {k}) matrix(1 {tilt} 0 1 0 0)"><rect x="{}" width="{}" height="{}" {}/>"#,
        g.w, -g.w, g.w, 0.4 * g.h, hex("hsl(213.69, 52%, 97.828%)").fill()
    );
    let lx = g.wx - g.w;
    gridlines(&mut under, lx, g.win_w, 0.0, 0.4 * g.h, Rgba::hex(66, 71, 112, 0.15));
    // .set: bottom 65px, or hanging above the band when the frame is under 240px tall.
    let top = if g.h < 240.0 { -49.0 } else { 0.4 * g.h - 65.0 - 50.0 };
    let sx = lx + g.win_w * 0.75 - 50.0;
    for (dx, dy, h, c) in [(0.0, 0.0, 50.0, "rgb(17,239,227)"), (50.0, 50.0, 32.0, "rgb(153,102,255)"), (50.0, 32.0, 18.0, "hsl(221.1, 99.822%, 44.876%)")] {
        let _ = write!(under, r#"<rect x="{}" y="{}" width="500" height="{h}" {}/>"#, sx + dx, top + dy, hex(c).fill());
    }
    under.push_str("</g>");
    gridlines(&mut under, g.wx, g.win_w, 0.0, g.h, Rgba::hex(255, 255, 255, 0.1));
    let _ = write!(
        under,
        r##"<rect x="{}" y="{}" width="{}" height="{}" rx="8" {}/><rect x="{}" y="{}" width="{}" height="{}" rx="7.5" fill="none" stroke="#0f395e"/>"##,
        g.wx, g.wy, g.win_w, g.win_h, hex("#0c2e4e").fill(),
        g.wx + 0.5, g.wy + 0.5, g.win_w - 1.0, g.win_h - 1.0
    );
    Decor { under, over: String::new() }
}
