//! ray.so's mintlify frame: MintlifyFrame.module.css.

use super::{Background, Decor, Geom, Look, hex, image};
use crate::color::Rgba;
use crate::theme::Theme;
use std::fmt::Write;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 12.0;
    s.bar = 40.0;
    s.bar_cy = 20.0;
    s.dot_r = 0.0;
    s.pad_top = 16.0;
    s.pad_x = 16.0;
    s.pad_bottom = 16.0;
    s.title_mono = false;
    s.title_x = Some(16.0);
    s.title_spacing = 0.4;
    s.shadows_without_background = true;
    s.rings.clear();
    s.bar_rule = Some(hex(if dark { "#141818" } else { "#dfdfdf" }));
    s.title_color = hex(if dark { "#55d799" } else { "#0d9373" });
    // The body and header fills are drawn by `chrome`, behind the window.
    s.window = Rgba::hex(0, 0, 0, 0.0);
    let shadows: &[(f32, f32, f32)] = if dark {
        &[(173.0, 48.0, 0.0), (110.0, 44.0, 0.01), (62.0, 37.0, 0.05), (28.0, 28.0, 0.09), (7.0, 15.0, 0.1)]
    } else {
        &[(173.0, 48.0, 0.0), (110.0, 44.0, 0.01), (62.0, 37.0, 0.03), (28.0, 28.0, 0.05), (7.0, 15.0, 0.06)]
    };
    s.shadows = shadows.iter().map(|&(dy, blur, a)| (dy, blur, 0.0, Rgba::hex(0, 0, 0, a))).collect();
    look.background = Background::Custom;
    look.decorate = Some(chrome);
    look
}

fn chrome(g: &Geom) -> Decor {
    let (body, head) = if g.dark { ("#070a08", "#010201") } else { ("#ffffff", "#fcfcfc") };
    let (x, y, w, h) = (g.wx, g.wy, g.win_w, g.win_h);
    let mut s = String::new();
    if g.background {
        let frame = if g.dark { "#121212" } else { "#f6fbf9" };
        s += &format!(r#"<rect width="{}" height="{}" fill="{frame}"/>"#, g.w, g.h);
        // .patternWrapper: 700x600 reaching 25px past the right edge, with a radial glow whose ellipse is 49.63% x 57.02% of it.
        let (wx, rx, ry) = (g.w + 25.0 - 700.0, 0.4963 * 700.0, 0.5702 * 600.0);
        s += &format!(
            r##"<defs><radialGradient id="mint-glow" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({} {}) scale({rx} {ry})"><stop offset="0.394" stop-color="#0d9373" stop-opacity="0.1"/><stop offset="1" stop-color="#000" stop-opacity="0"/></radialGradient></defs><rect x="{wx}" y="0" width="700" height="600" fill="url(#mint-glow)"/>"##,
            wx + 0.5899 * 700.0,
            -0.072 * 600.0
        );
        // .pattern: 600px wide, right edge flush with the wrapper's; the svg is 790x640.
        let data: &[u8] = if g.dark {
            include_bytes!("../../assets/rayso/mintlify-pattern-dark.svg")
        } else {
            include_bytes!("../../assets/rayso/mintlify-pattern-light.svg")
        };
        s += &image(data, "image/svg+xml", g.w + 25.0 - 600.0, 0.0, 600.0, 600.0 * 640.0 / 790.0, "");
    }
    let r = 12.0;
    s += &format!(
        r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{body}"/><path d="M{x} {}V{}a{r} {r} 0 0 1 {r} -{r}H{}a{r} {r} 0 0 1 {r} {r}V{}Z" fill="{head}"/>"##,
        y + 40.0, y + r, x + w - r, y + 40.0
    );
    // .fileName:before: a 1px line across the title and its 16px padding, as wide as the title and its padding (the sizer's trailing space collapses).
    let mut over = String::new();
    if let Some(t) = &g.title {
        let _ = write!(over, r#"<rect x="{x}" y="{}" width="{}" height="1" fill="{}"/>"#, y + 39.0, t.w + 32.0, if g.dark { "#55d799" } else { "#0d9373" });
    }
    Decor { under: s, over }
}
