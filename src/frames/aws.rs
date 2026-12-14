//! ray.so's AwsFrame: a flat canvas with grid lines along the window's four edges.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    // .awsWindow is just the Editor: no fill, header, border or shadow.
    st.bar = 0.0;
    st.dot_r = 0.0;
    st.pad_bottom = 16.0;
    st.window = Rgba::hex(0, 0, 0, 0.0);
    st.rings.clear();
    st.shadows.clear();
    // globals.css --line-number
    st.line_number = Some(if dark { Rgba::hex(255, 255, 255, 0.2) } else { Rgba::hex(0, 0, 0, 0.2) });
    look.background = Background::Solid(if dark { hex("#151d26") } else { hex("#fff") });
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    let c = if g.dark { hex("#233242") } else { hex("#d2d2d2") }.fill();
    // .awsGridlinesHorizontal spans left -150px, width 1200px; .awsGridlinesVertical runs 150px past top and bottom.
    // ray.so caps the window's width, so 1200px always reaches past it; ours grows with the code.
    let (x0, x1) = ((g.wx - 150.0).max(0.0), (g.wx + 1050.0).max(g.wx + g.win_w + 150.0).min(g.w));
    let (y0, y1) = ((g.wy - 150.0).max(0.0), (g.wy + g.win_h + 150.0).min(g.h));
    let under = format!(
        r#"<rect x="{x0}" y="{}" width="{}" height="1" {c}/><rect x="{x0}" y="{}" width="{}" height="1" {c}/><rect x="{}" y="{y0}" width="1" height="{}" {c}/><rect x="{}" y="{y0}" width="1" height="{}" {c}/>"#,
        g.wy,
        x1 - x0,
        g.wy + g.win_h - 1.0,
        x1 - x0,
        g.wx,
        y1 - y0,
        g.wx + g.win_w - 1.0,
        y1 - y0,
    );
    Decor { under, over: String::new() }
}
