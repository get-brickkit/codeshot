//! ray.so's DefaultFrame, with the backgrounds DefaultFrame.module.css gives bitmap, noir and ice.

use super::{Background, Decor, Geom, Look, hex, image};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    match theme.id.as_str() {
        // .bitmap: a white window (black at 88% in dark mode) over manifesto.png, black behind.
        "bitmap" => {
            look.style.window = if dark { Rgba::hex(0, 0, 0, 0.88) } else { Rgba::hex(255, 255, 255, 0.95) };
            look.background = Background::Custom;
            look.decorate = Some(bitmap);
        }
        // .noir: distortion.png, covering.
        "noir" => {
            look.style.window = if dark { Rgba::hex(0, 0, 0, 0.9) } else { Rgba::hex(255, 255, 255, 0.95) };
            look.background = Background::Custom;
            look.decorate = Some(noir);
        }
        // .ice: a flat color with a 17px dot grid, and a lighter shadow.
        "ice" => {
            look.background = Background::Custom;
            look.decorate = Some(ice);
            look.style.shadows = vec![(4.0, 6.0, 0.0, Rgba::hex(0, 0, 0, 0.05))];
        }
        _ => {}
    }
    look
}

fn bitmap(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    // background-position: center top; background-size: 100% (width), natural aspect.
    let (iw, ih) = (1840.0, 1641.0);
    let h = g.w * ih / iw;
    let under = format!(
        r##"<rect width="{}" height="{}" fill="#000"/>{}"##,
        g.w,
        g.h,
        image(include_bytes!("../../assets/rayso/manifesto.png"), "image/png", 0.0, 0.0, g.w, h, r#"preserveAspectRatio="none""#)
    );
    Decor { under, over: String::new() }
}

fn noir(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    // background-size: cover, centered.
    let under = image(include_bytes!("../../assets/rayso/distortion.webp"), "image/webp", 0.0, 0.0, g.w, g.h, r#"preserveAspectRatio="xMidYMid slice""#);
    Decor { under, over: String::new() }
}

fn ice(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    let (bg, dot) = if g.dark { (hex("#0e0e0e"), Rgba::hex(255, 255, 255, 0.09)) } else { (hex("#f6f6f6"), Rgba::hex(0, 0, 0, 0.12)) };
    // radial-gradient(dot 1px, transparent 0) at 17px, positioned -8.5px: a 1px dot centered in each tile.
    let under = format!(
        r#"<defs><pattern id="ice" width="17" height="17" patternUnits="userSpaceOnUse" x="-8.5" y="-8.5"><circle cx="8.5" cy="8.5" r="1" {}/></pattern></defs><rect width="{}" height="{}" {}/><rect width="{}" height="{}" fill="url(#ice)"/>"#,
        dot.fill(), g.w, g.h, bg.fill(), g.w, g.h
    );
    Decor { under, over: String::new() }
}
