//! ray.so's tailwind frame: TailwindFrame.module.css. The display-p3 colors are written as their sRGB equivalents.

use super::{Background, Decor, Geom, Look, hex, image};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 8.0;
    // .header is 34px tall including its bottom border, below the window's 1px border.
    s.bar = 35.0;
    s.bar_cy = 17.5;
    s.dot_r = 5.0;
    s.dot_x = 1.0 + 12.0 + 5.0;
    s.dot_step = 10.0 + 9.0;
    // ray.so's header holds only the dots.
    s.title_color = Rgba::hex(0, 0, 0, 0.0);
    s.title_x = Some(0.0);
    s.pad_top = 16.0;
    s.pad_x = 17.0;
    s.pad_bottom = 17.0;
    s.shadows.clear();
    let border = Rgba::hex(0xd2, 0xf1, 0xff, 0.25);
    if dark {
        s.window = hex("#1e293b");
        s.dot_color = hex("#475569");
        s.bar_rule = Some(Rgba::hex(255, 255, 255, 0.1));
        s.rings = vec![(-0.5, 1.0, border)];
    } else {
        s.window = Rgba::hex(255, 255, 255, 0.75);
        s.dot_color = hex("#e2e8f0");
        s.bar_rule = Some(Rgba::hex(0, 0, 0, 0.1));
        s.rings = vec![(-0.5, 1.0, border), (0.5, 1.0, Rgba::hex(0x0f, 0x17, 0x2a, 0.1))];
        s.shadows = vec![(2.0, 4.0, 0.0, Rgba::hex(0, 0, 0, 0.06))];
    }
    look.background = Background::Custom;
    look.decorate = Some(backdrop);
    look
}

fn backdrop(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    let mut s = String::new();
    s += &format!(r#"<rect width="{}" height="{}" fill="{}"/>"#, g.w, g.h, if g.dark { "#0f172a" } else { "#ffffff" });
    // .beams: 1293px wide, centered, 200px left of center and 200px above the top in dark mode.
    let (bx, by) = if g.dark { (g.w / 2.0 - 646.5 - 200.0, -200.0) } else { (g.w / 2.0 - 646.5, 0.0) };
    s += &image(include_bytes!("../../assets/rayso/tailwind-beams.webp"), "image/webp", bx, by, 1293.0, 350.0, "");

    // Grid lines sit 1.5rem outside the window's padding box and fade over their last 4rem at both ends.
    let line = if g.dark { Rgba::hex(255, 255, 255, 0.1) } else { Rgba::hex(0x02, 0x06, 0x17, 0.1) };
    let (px, py, pw, ph) = (g.wx + 1.0, g.wy + 1.0, g.win_w - 2.0, g.win_h - 2.0);
    let fade = |id: &str, x1: f32, y1: f32, x2: f32, y2: f32, len: f32| {
        let k = 64.0 / len;
        format!(
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0" {}/><stop offset="{k}" {}/><stop offset="{}" {}/><stop offset="1" {}/></linearGradient>"#,
            Rgba { a: 0.0, ..line }.stop(), line.stop(), 1.0 - k, line.stop(), Rgba { a: 0.0, ..line }.stop()
        )
    };
    let (hl, vl) = (pw + 128.0, ph + 128.0);
    s += "<defs>";
    s += &fade("tw-h", px - 64.0, 0.0, px - 64.0 + hl, 0.0, hl);
    s += &fade("tw-v", 0.0, py - 64.0, 0.0, py - 64.0 + vl, vl);
    s += "</defs>";
    for y in [py - 24.0, py + ph + 24.0 - 1.0] {
        s += &format!(r##"<rect x="{}" y="{y}" width="{hl}" height="1" fill="url(#tw-h)"/>"##, px - 64.0);
    }
    for x in [px - 24.0, px + pw + 24.0 - 1.0] {
        s += &format!(r##"<rect x="{x}" y="{}" width="1" height="{vl}" fill="url(#tw-v)"/>"##, py - 64.0);
    }

    // .gradient: a 32px strip starting 1.5rem under the window, clipping a 2px sky-to-pink line and its blurred glow.
    let (gx, gy) = (px + 20.0, py + ph + 24.0 - 1.0);
    let gw = (0.8 * pw).clamp(224.0, 640.0);
    let stops = [
        (0.0, hex("#38bdf8"), 0.0),
        (0.3229, hex("#0ea5e9"), 1.0),
        (0.6719, hex("#ec4899"), 0.3),
        (1.0, hex("#ec4899"), 0.0),
    ]
    .map(|(o, c, a)| format!(r#"<stop offset="{o}" {}/>"#, Rgba { a, ..c }.stop()))
    .concat();
    s += &format!(
        r##"<defs><linearGradient id="tw-g" x1="0" x2="1" y1="0" y2="0">{stops}</linearGradient><clipPath id="tw-c"><rect x="{gx}" y="{gy}" width="{pw}" height="32"/></clipPath><filter id="tw-b4" filterUnits="userSpaceOnUse" x="{}" y="{}" width="{}" height="40"><feGaussianBlur stdDeviation="4"/></filter><filter id="tw-b1" filterUnits="userSpaceOnUse" x="{}" y="{}" width="{}" height="40"><feGaussianBlur stdDeviation="1"/></filter></defs><g clip-path="url(#tw-c)"><rect x="{gx}" y="{}" width="{gw}" height="2" fill="url(#tw-g)" filter="url(#tw-b4)"/><rect x="{gx}" y="{}" width="{gw}" height="2" fill="url(#tw-g)" filter="url(#tw-b1)"/></g>"##,
        gx - 20.0, gy - 20.0, gw + 40.0, gx - 20.0, gy - 20.0, gw + 40.0, gy - 1.0, gy - 1.0
    );
    Decor { under: s, over: String::new() }
}
