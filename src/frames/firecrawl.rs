//! ray.so's FirecrawlFrame: a black (white in light mode) canvas, an orange ASCII flame fading in
//! at the window's foot, and a grid whose lines cross at the window's corners, marked with stars.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::fonts;
use crate::theme::Theme;
use std::fmt::Write;

const ART: &str = include_str!("../../assets/rayso/firecrawl-ascii.txt");
/// FIRECRAWL_STAR_PATH, a filled plus in a 22x21 box.
const STAR: &str = "M10.5 4C10.5 7.31371 7.81371 10 4.5 10H0.5V11H4.5C7.81371 11 10.5 13.6863 10.5 17V21H11.5V17C11.5 13.6863 14.1863 11 17.5 11H21.5V10H17.5C14.1863 10 11.5 7.31371 11.5 4V0H10.5V4Z";

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let st = &mut look.style;
    // .window has no fill, border or header; the Editor's 16px padding is all that frames the code.
    st.bar = 0.0;
    st.dot_r = 0.0;
    st.pad_bottom = 16.0;
    st.window = Rgba::hex(0, 0, 0, 0.0);
    st.rings.clear();
    st.shadows.clear();
    // globals.css --line-number
    st.line_number = Some(if dark { Rgba::hex(255, 255, 255, 0.2) } else { Rgba::hex(0, 0, 0, 0.2) });
    look.background = Background::Solid(if dark { Rgba::hex(0, 0, 0, 1.0) } else { Rgba::hex(255, 255, 255, 1.0) });
    look.decorate = Some(decorate);
    look
}

fn decorate(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    // .asciiArt: font-size 1.3cqw of the window's width, line-height 1, every line centered.
    let size = g.win_w * 0.013;
    let face = fonts::FONTS[0].face(false);
    let cell = fonts::advance(&face, '0', size);
    let (top, bottom) = (g.wy + g.win_h - size * ART.lines().count() as f32, g.wy + g.win_h);
    let m = fonts::metrics(&face, size);
    let mut d = String::new();
    for (i, line) in ART.lines().enumerate() {
        let x = g.wx + (g.win_w - line.chars().count() as f32 * cell) / 2.0;
        let baseline = top + (i as f32 + 0.5) * size + (m.ascent + m.descent) / 2.0;
        fonts::text(&mut d, &face, line, x, baseline, size, 0.0);
    }
    // The mask-image fades from 10% to 90% opacity down the block, 50% at the middle.
    let orange = hex("#f97316");
    let under = format!(
        r#"<defs><linearGradient id="fc-art" gradientUnits="userSpaceOnUse" x1="0" y1="{top}" x2="0" y2="{bottom}"><stop offset="0" {}/><stop offset=".5" {}/><stop offset="1" {}/></linearGradient></defs><path d="{d}" fill="url(#fc-art)"/>"#,
        Rgba { a: 0.1, ..orange }.stop(),
        Rgba { a: 0.5, ..orange }.stop(),
        Rgba { a: 0.9, ..orange }.stop(),
    );

    // The overlay's canvas spans the frame; the lines run through the padding inset on each side.
    let grid = if g.dark { hex("#444") } else { hex("#ededed") };
    let (l, t, r, b) = (g.padding, g.padding, g.w - g.padding, g.h - g.padding);
    let mut over = format!(
        r#"<path d="M0 {t}H{w}M0 {b}H{w}M{l} 0V{h}M{r} 0V{h}" fill="none" stroke-width="1" {}/>"#,
        grid.stroke(),
        w = g.w,
        h = g.h
    );
    for (x, y) in [(l, t), (r, t), (l, b), (r, b)] {
        let _ = write!(over, r#"<path transform="translate({} {})" d="{STAR}" {}/>"#, x - 11.0, y - 10.5, grid.fill());
    }
    Decor { under, over }
}
