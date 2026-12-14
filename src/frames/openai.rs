//! ray.so's openai frame: OpenAIFrame.module.css.

use super::{Background, Decor, Geom, Look, hex};
use crate::color::Rgba;
use crate::theme::Theme;

pub fn look(theme: &Theme, dark: bool) -> Look {
    let mut look = super::rayso(theme, dark);
    let s = &mut look.style;
    s.radius = 8.0;
    s.bar = 0.0;
    s.dot_r = 0.0;
    // .line:not(.highlighted-line) when a line is highlighted; its grayscale filter is not drawn.
    s.dim_others = Some(0.5);
    s.shadows_without_background = true;
    // A 0.5px border inside the 16px editor padding.
    s.pad_top = 16.5;
    s.pad_x = 16.5;
    s.pad_bottom = 16.5;
    let shadows: &[(f32, f32, f32)] = if dark {
        &[(100.0, 89.0, 0.07), (41.778, 37.182, 0.05), (22.336, 19.879, 0.04), (12.522, 11.144, 0.04), (6.65, 5.919, 0.03), (2.767, 2.463, 0.02)]
    } else {
        &[(73.0, 83.0, 0.03), (4.855, 5.52, 0.01), (2.02, 2.297, 0.01)]
    };
    s.shadows = shadows.iter().map(|&(dy, blur, a)| (dy, blur, 0.0, Rgba::hex(0, 0, 0, a))).collect();
    if dark {
        s.window = hex("#232b41");
        s.rings = vec![(-0.25, 0.5, Rgba::hex(255, 255, 255, 0.1))];
        s.line_number = Some(Rgba::hex(255, 255, 255, 0.2));
    } else {
        s.window = hex("#fff");
        s.rings = vec![(-0.25, 0.5, Rgba::hex(0, 0, 0, 0.1))];
        // hsla(240, 12%, 71%, 1)
        s.line_number = Some(hex("#acacbe"));
    }
    look.background = Background::Custom;
    look.decorate = Some(backdrop);
    look
}

fn backdrop(g: &Geom) -> Decor {
    if !g.background {
        return Decor::default();
    }
    if g.dark {
        return Decor { under: format!(r##"<rect width="{}" height="{}" fill="#121a29"/>"##, g.w, g.h), over: String::new() };
    }
    // linear-gradient(238deg, #f1f0f4, #f8f8fd), as render.rs builds the 140deg one.
    let (sin, cos) = 238f32.to_radians().sin_cos();
    let half = (g.w * sin.abs() + g.h * cos.abs()) / 2.0;
    let (cx, cy, dx, dy) = (g.w / 2.0, g.h / 2.0, sin * half, -cos * half);
    let under = format!(
        r##"<defs><linearGradient id="openai" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" stop-color="#f1f0f4"/><stop offset="1" stop-color="#f8f8fd"/></linearGradient></defs><rect width="{}" height="{}" fill="url(#openai)"/>"##,
        cx - dx, cy - dy, cx + dx, cy + dy, g.w, g.h
    );
    Decor { under, over: String::new() }
}
