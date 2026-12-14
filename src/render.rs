//! Lays out a ray.so-style window as SVG and rasterizes it with resvg.
//! Sizes follow ray.so's CSS: 15px code on a 22.5px line, an 18px-radius window, 14px controls.

use crate::color::{self, Rgba};
use crate::fonts::{self, Font};
use crate::theme::{Frame, Theme};
use std::fmt::Write;
use std::sync::LazyLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::FontStyle;
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

pub const PADDINGS: [u32; 4] = [16, 32, 64, 128];
const LETTER_SPACING: f32 = 0.1;
/// The Brick knot, from www/public/brand/logo.svg (viewBox 0 0 1254 1254).
const LOGO: [&str; 2] = [
    "M870 412 L869 697 L739 771 L916 877 L1071 788 L1070 527 Z",
    "M626 150 L183 403 L183 722 L372 846 L372 514 L626 371 L627 505 L410 629 L410 842 L783 1073 L920 995 L919 902 L470 633 L630 540 L830 658 L830 266 Z",
];

pub static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_newlines);

pub struct Options<'a> {
    pub code: &'a str,
    pub syntax: &'a SyntaxReference,
    pub theme: &'a Theme,
    pub dark: Option<bool>,
    pub title: Option<&'a str>,
    pub padding: u32,
    pub background: bool,
    pub line_numbers: Option<bool>,
    pub highlight: &'a [(usize, usize)],
    pub font: Option<&'a str>,
    pub scale: f32,
}

/// Finds a language by name or extension, as Shiki's ids do (`ts`, `tsx`, `bash`, `rust`).
pub fn syntax(lang: &str) -> Option<&'static SyntaxReference> {
    let lang = lang.to_ascii_lowercase();
    SYNTAXES
        .find_syntax_by_token(&lang)
        .or_else(|| SYNTAXES.syntaxes().iter().find(|s| s.name.eq_ignore_ascii_case(&lang)))
}

/// Parses "2,5-7" into inclusive 1-based ranges. Ranges stay ranges, so "1-999999999" costs nothing.
pub fn parse_ranges(spec: &str) -> Result<Vec<(usize, usize)>, String> {
    spec.split(',')
        .map(|part| {
            let (a, b) = part.split_once('-').unwrap_or((part, part));
            match (a.trim().parse::<usize>(), b.trim().parse::<usize>()) {
                (Ok(a), Ok(b)) if a >= 1 && b >= a => Ok((a, b)),
                _ => Err(format!("bad line range \"{part}\"")),
            }
        })
        .collect()
}

struct RaysoColors {
    bg: Rgba,
    control: Rgba,
    title: Rgba,
    shadow_border: Rgba,
    highlight_border: Rgba,
}

// ray.so app/globals.css.
const DARK: RaysoColors = RaysoColors {
    bg: Rgba::hex(0, 0, 0, 0.75),
    control: Rgba::hex(255, 255, 255, 0.2),
    title: Rgba::hex(255, 255, 255, 0.6),
    shadow_border: Rgba::hex(0, 0, 0, 0.8),
    highlight_border: Rgba::hex(255, 255, 255, 0.3),
};
const LIGHT: RaysoColors = RaysoColors {
    bg: Rgba::hex(255, 255, 255, 0.75),
    control: Rgba::hex(0, 0, 0, 0.2),
    title: Rgba::hex(0, 0, 0, 0.6),
    shadow_border: Rgba::hex(0, 0, 0, 0.1),
    highlight_border: Rgba::hex(255, 255, 255, 0.75),
};

/// The window's measurements and colors, from ray.so's CSS or from brickkit.dev's code block.
struct Style {
    radius: f32,
    font_size: f32,
    line: f32,
    /// Height of the title bar, and the y of its dots' centers.
    bar: f32,
    bar_cy: f32,
    /// A 1px rule under the bar.
    bar_rule: Option<Rgba>,
    dot_r: f32,
    dot_x: f32,
    dot_step: f32,
    dot_color: Rgba,
    title_mono: bool,
    title_color: Rgba,
    /// None centers the title; Some(x) starts it x from the window's left edge.
    title_x: Option<f32>,
    pad_top: f32,
    pad_x: f32,
    pad_bottom: f32,
    window: Rgba,
    /// (outset, stroke width, color); a negative outset draws inside the window.
    rings: Vec<(f32, f32, Rgba)>,
    /// (y offset, blur, spread, color), as CSS box-shadow.
    shadows: Vec<(f32, f32, f32, Rgba)>,
    highlight_bg: Rgba,
    highlight_bar: Rgba,
}

fn style(theme: &Theme, dark: bool) -> Style {
    let fg = theme.foreground(dark);
    if theme.frame == Frame::Brick {
        // www/src/styles/app.css: .demo-window, .demo-window-bar, .hero-window, .home-code pre.
        let var = |name: &str| theme.color(dark, name).unwrap_or(fg);
        let (border, accent) = (var("--brick-border"), var("--brick-accent"));
        return Style {
            radius: 0.0,
            font_size: 13.0,
            line: 13.0 * 1.7,
            bar: 40.0,
            bar_cy: 20.0,
            bar_rule: Some(border),
            dot_r: 5.0,
            dot_x: 14.0 + 5.0,
            dot_step: 10.0 + 7.0,
            dot_color: border,
            title_mono: true,
            title_color: var("--brick-muted"),
            title_x: Some(14.0 + 3.0 * 10.0 + 3.0 * 7.0 + 8.0),
            pad_top: 16.0,
            pad_x: 20.0,
            pad_bottom: 16.0,
            window: var("--brick-card"),
            rings: vec![(-0.5, 1.0, border)],
            shadows: vec![(28.0, 64.0, -28.0, var("--brick-shadow"))],
            highlight_bg: Rgba { a: 0.12, ..accent },
            highlight_bar: accent,
        };
    }
    // ray.so app/globals.css and DefaultFrame.module.css.
    let frame = if dark { &DARK } else { &LIGHT };
    Style {
        radius: 18.0,
        font_size: 15.0,
        line: 22.5,
        bar: 34.0,
        bar_cy: 22.0,
        bar_rule: None,
        dot_r: 7.0,
        dot_x: 16.0 + 7.0,
        dot_step: 14.0 + 9.0,
        dot_color: frame.control,
        title_mono: false,
        title_color: frame.title,
        title_x: None,
        pad_top: 16.0,
        pad_x: 16.0,
        pad_bottom: 21.0,
        window: frame.bg,
        rings: vec![(0.5, 1.0, frame.highlight_border), (1.25, 0.5, frame.shadow_border)],
        shadows: [(12.0, 10.0, 0.06), (41.8, 33.4, 0.086), (100.0, 80.0, 0.12)]
            .map(|(dy, blur, a)| (dy, blur, 0.0, Rgba::hex(0, 0, 0, a)))
            .to_vec(),
        highlight_bg: theme
            .color(dark, "--ray-highlight")
            .unwrap_or(if dark { Rgba::hex(255, 255, 255, 0.08) } else { Rgba::hex(0, 0, 0, 0.05) }),
        highlight_bar: theme.color(dark, "--ray-highlight-border").unwrap_or(fg),
    }
}

pub fn svg(o: &Options) -> Result<(String, f32, f32), String> {
    let theme = o.theme;
    let dark = theme.is_dark(o.dark);
    let fg = theme.foreground(dark);
    let st = style(theme, dark);
    // Themes may name a font that isn't built in (Söhne Mono is commercial).
    let font: &Font = o.font.or(theme.font.as_deref()).and_then(fonts::find).unwrap_or(&fonts::FONTS[0]);
    let (regular, bold) = (font.face(false), font.face(true));
    let size = st.font_size;
    let m = fonts::metrics(&regular, size);
    let adv = fonts::advance(&regular, '0', size) + LETTER_SPACING;
    let p = o.padding as f32;

    let code = o.code.replace('\t', "  ");
    let code = code.trim_end();
    let syn = theme.syntect(dark);
    let mut hl = HighlightLines::new(o.syntax, &syn);
    let mut lines = Vec::new();
    for line in LinesWithEndings::from(code) {
        lines.push(hl.highlight_line(line, &SYNTAXES).map_err(|e| format!("highlighting failed: {e}"))?);
    }
    if lines.is_empty() {
        lines.push(vec![]);
    }

    // shortcut: every character takes one cell, so CJK and emoji overlap; measure wide chars if that matters.
    let cols = code.lines().map(|l| l.chars().count()).max().unwrap_or(0);
    let digits = lines.len().to_string().len();
    let gutter = if o.line_numbers.unwrap_or(theme.line_numbers) { digits as f32 * adv + 20.0 } else { 0.0 };
    let (title_face, title_spacing) = if st.title_mono { (&regular, 0.0) } else { (&*fonts::INTER, 0.32) };
    let title_w = o.title.map_or(0.0, |t| fonts::width(title_face, t, 12.0, title_spacing));
    let title_room = match st.title_x {
        Some(x) => x + title_w + 14.0,
        None => 2.0 * 92.0 + title_w,
    };
    let win_w = (2.0 * st.pad_x + (gutter + cols as f32 * adv).max(28.0 * adv)).max(title_room);
    let win_h = st.bar + st.pad_top + lines.len() as f32 * st.line + st.pad_bottom;
    let (w, h) = (win_w + 2.0 * p, win_h + 2.0 * p);
    let (wx, wy) = (p, p);
    let r = st.radius;

    let mut s = String::new();
    let _ = write!(s, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);

    if o.background {
        s.push_str("<defs>");
        if theme.frame == Frame::Brick {
            // The hero's fades over its dither (.brick-hero::after); png() paints the dither underneath.
            let bg = theme.color(dark, "--brick-background").unwrap_or(fg);
            let _ = write!(
                s,
                r#"<linearGradient id="top" x1="0" y1="0" x2="0" y2="1"><stop offset="0" {}/><stop offset="0.18" {}/></linearGradient><linearGradient id="bottom" x1="0" y1="1" x2="0" y2="0"><stop offset="0.06" {}/><stop offset="0.52" {}/></linearGradient>"#,
                bg.stop(), Rgba { a: 0.0, ..bg }.stop(), bg.stop(), Rgba { a: 0.0, ..bg }.stop()
            );
        } else {
            let from = color::parse(&theme.background.from).ok_or("bad theme background")?;
            let to = color::parse(&theme.background.to).ok_or("bad theme background")?;
            // CSS linear-gradient(140deg): the line runs at 140° from "to top", long enough to reach the corners.
            let (sin, cos) = 140f32.to_radians().sin_cos();
            let half = (w * sin.abs() + h * cos.abs()) / 2.0;
            let (cx, cy, dx, dy) = (w / 2.0, h / 2.0, sin * half, -cos * half);
            let _ = write!(
                s,
                r#"<linearGradient id="bg" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" {}/><stop offset="1" {}/></linearGradient>"#,
                cx - dx, cy - dy, cx + dx, cy + dy, from.stop(), to.stop()
            );
        }
        // A box-shadow is not drawn under its box, so the shadows are masked to outside the window.
        let _ = write!(
            s,
            r#"<mask id="outside" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><rect width="{w}" height="{h}" fill="white"/><rect x="{wx}" y="{wy}" width="{win_w}" height="{win_h}" rx="{r}" fill="black"/></mask>"#
        );
        for (i, (_, blur, _, _)) in st.shadows.iter().enumerate() {
            let _ = write!(
                s,
                r#"<filter id="s{i}" filterUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><feGaussianBlur stdDeviation="{}"/></filter>"#,
                blur / 2.0
            );
        }
        s.push_str("</defs>");
        if theme.frame == Frame::Brick {
            let _ = write!(s, r#"<rect width="{w}" height="{h}" fill="url(#top)"/><rect width="{w}" height="{h}" fill="url(#bottom)"/>"#);
        } else {
            let _ = write!(s, r#"<rect width="{w}" height="{h}" fill="url(#bg)"/>"#);
        }
        s.push_str(r#"<g mask="url(#outside)">"#);
        for (i, (dy, _, spread, c)) in st.shadows.iter().enumerate() {
            let _ = write!(
                s,
                r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{r}" {} filter="url(#s{i})"/>"#,
                wx - spread, wy + dy - spread, win_w + 2.0 * spread, win_h + 2.0 * spread, c.fill()
            );
        }
        s.push_str("</g>");
    }

    let _ = write!(s, r#"<rect x="{wx}" y="{wy}" width="{win_w}" height="{win_h}" rx="{r}" {}/>"#, st.window.fill());
    for (out, width, c) in &st.rings {
        let _ = write!(
            s,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="none" stroke-width="{width}" {}/>"#,
            wx - out, wy - out, win_w + 2.0 * out, win_h + 2.0 * out, (r + out).max(0.0), c.stroke()
        );
    }
    if let Some(c) = st.bar_rule {
        let _ = write!(s, r#"<rect x="{wx}" y="{}" width="{win_w}" height="1" {}/>"#, wy + st.bar - 1.0, c.fill());
    }

    let cy = wy + st.bar_cy;
    for i in 0..3 {
        let _ = write!(s, r#"<circle cx="{}" cy="{cy}" r="{}" {}/>"#, wx + st.dot_x + i as f32 * st.dot_step, st.dot_r, st.dot_color.fill());
    }
    if let Some(title) = o.title {
        let mut d = String::new();
        let tm = fonts::metrics(title_face, 12.0);
        let x = st.title_x.map_or(wx + (win_w - title_w) / 2.0, |x| wx + x);
        fonts::text(&mut d, title_face, title, x, cy + tm.cap_height / 2.0, 12.0, title_spacing);
        let _ = write!(s, r#"<path d="{d}" {}/>"#, st.title_color.fill());
    }

    let code_x = wx + st.pad_x + gutter;
    for (i, tokens) in lines.iter().enumerate() {
        let top = wy + st.bar + st.pad_top + i as f32 * st.line;
        let baseline = top + (st.line - (m.ascent - m.descent)) / 2.0 + m.ascent;
        if o.highlight.iter().any(|&(a, b)| (a..=b).contains(&(i + 1))) {
            let _ = write!(s, r#"<rect x="{wx}" y="{top}" width="{win_w}" height="{}" {}/>"#, st.line, st.highlight_bg.fill());
            let _ = write!(s, r#"<rect x="{wx}" y="{top}" width="2" height="{}" {}/>"#, st.line, st.highlight_bar.fill());
        }
        if gutter > 0.0 {
            let n = (i + 1).to_string();
            let mut d = String::new();
            fonts::text(&mut d, &regular, &n, code_x - 20.0 - n.len() as f32 * adv, baseline, size, LETTER_SPACING);
            let _ = write!(s, r#"<path d="{d}" {} opacity="0.35"/>"#, fg.fill());
        }
        let mut col = 0;
        for (style, text) in tokens {
            let face = if style.font_style.contains(FontStyle::BOLD) { &bold } else { &regular };
            let mut d = String::new();
            for c in text.trim_end_matches(['\n', '\r']).chars() {
                if !c.is_whitespace() {
                    fonts::glyph(&mut d, face, c, code_x + col as f32 * adv, baseline, size);
                }
                col += 1;
            }
            if !d.is_empty() {
                let c = style.foreground;
                let _ = write!(s, r#"<path d="{d}" {}/>"#, Rgba::hex(c.r, c.g, c.b, c.a as f32 / 255.0).fill());
            }
        }
    }

    if o.background && theme.watermark && o.padding >= 32 {
        // The mark sits on the background: the Brick theme's follows its mode, the others' are fixed.
        let mark = if theme.frame == Frame::Brick {
            Rgba { a: 0.85, ..fg }
        } else if theme.prefers.as_deref() == Some("light") {
            Rgba::hex(0x17, 0x17, 0x16, 0.85)
        } else {
            Rgba::hex(255, 255, 255, 0.85)
        };
        let size = (p * 0.4).min(22.0);
        let text_size = size * 0.62;
        let text_w = fonts::width(&fonts::INTER, "brickkit.dev", text_size, 0.0);
        let center = h - p / 2.0;
        let text_x = w - p - text_w;
        let logo_x = text_x - 8.0 - size;
        let k = size / 1254.0;
        let _ = write!(s, r#"<g transform="translate({logo_x} {}) scale({k})" {}>"#, center - size / 2.0, mark.fill());
        for d in LOGO {
            let _ = write!(s, r#"<path d="{d}"/>"#);
        }
        let mut d = String::new();
        let im = fonts::metrics(&fonts::INTER, text_size);
        fonts::text(&mut d, &fonts::INTER, "brickkit.dev", text_x, center + im.cap_height / 2.0, text_size, 0.0);
        let _ = write!(s, r#"</g><path d="{d}" {}/>"#, mark.fill());
    }

    s.push_str("</svg>");
    Ok((s, w, h))
}

pub fn png(o: &Options) -> Result<Vec<u8>, String> {
    let (svg, w, h) = svg(o)?;
    let tree = resvg::usvg::Tree::from_str(&svg, &Default::default(), &Default::default()).map_err(|e| format!("svg: {e}"))?;
    let (pw, ph) = ((w * o.scale).ceil() as u32, (h * o.scale).ceil() as u32);
    let mut pixmap = resvg::tiny_skia::Pixmap::new(pw, ph).ok_or("image too large")?;
    if o.background && o.theme.frame == Frame::Brick {
        dither(&mut pixmap, o.theme, o.theme.is_dark(o.dark), o.scale);
    }
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(o.scale, o.scale), &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|e| format!("png: {e}"))
}

/// The brickkit.dev hero background (www/src/components/pixel-field.tsx and heroField in
/// www/src/routes/index.tsx): a 4x4 Bayer dither of a glow, in 3px cells, from the page color
/// toward the brick accent.
fn dither(pixmap: &mut resvg::tiny_skia::Pixmap, theme: &Theme, dark: bool, scale: f32) {
    const CELL: f32 = 3.0;
    const BAYER: [u32; 16] = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
    const STEPS: [f32; 5] = [0.0, 0.14, 0.28, 0.46, 0.68];
    let fg = theme.foreground(dark);
    let bg = theme.color(dark, "--brick-background").unwrap_or(fg);
    let accent = theme.color(dark, "--brick-dither").or(theme.color(dark, "--brick-accent")).unwrap_or(fg);
    let mix = |a: u8, b: u8, t: f32| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
    let palette = STEPS.map(|t| {
        resvg::tiny_skia::PremultipliedColorU8::from_rgba(mix(bg.r, accent.r, t), mix(bg.g, accent.g, t), mix(bg.b, accent.b, t), 255)
            .expect("opaque")
    });
    let field = |x: f32, y: f32| (-((y - 0.5) / 0.26).powi(2)).exp() * (0.25 + 0.75 * x.powf(1.4));
    let noise = |x: u32, y: u32| ((x.wrapping_mul(0x1656_67b1) ^ y.wrapping_mul(0x27d4_eb2f)) % 1024) as f32;

    let (pw, ph) = (pixmap.width(), pixmap.height());
    let cell = CELL * scale;
    let (cols, rows) = ((pw as f32 / cell).ceil() as u32, (ph as f32 / cell).ceil() as u32);
    let levels = (STEPS.len() - 1) as f32;
    let step = |x: u32, y: u32| {
        let jitter = (noise(x, y) / 1024.0 - 0.5) * 0.06;
        let v = (field(x as f32 / cols as f32, y as f32 / rows as f32) + jitter).clamp(0.0, 1.0) * levels;
        let base = v.floor();
        let threshold = (BAYER[((y & 3) * 4 + (x & 3)) as usize] as f32 + 0.5) / 16.0;
        (if v - base > threshold { (base + 1.0).min(levels) } else { base }) as usize
    };
    let pixels = pixmap.pixels_mut();
    for py in 0..ph {
        let y = (py as f32 / cell) as u32;
        for px in 0..pw {
            pixels[(py * pw + px) as usize] = palette[step((px as f32 / cell) as u32, y)];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::THEMES;

    const CODE: &str = "const a = 1;\nif (a === 1) console.log(\"ok\");";
    const PNG: [u8; 4] = [0x89, b'P', b'N', b'G'];

    fn opts(theme: &'static Theme) -> Options<'static> {
        Options {
            code: CODE,
            syntax: syntax("ts").unwrap(),
            theme,
            dark: None,
            title: Some("a.ts"),
            padding: 64,
            background: true,
            line_numbers: None,
            highlight: &[(2, 2)],
            font: None,
            scale: 1.0,
        }
    }

    #[test]
    fn every_theme_renders_in_both_modes() {
        for theme in THEMES.iter() {
            for dark in [true, false] {
                let png = png(&Options { dark: Some(dark), ..opts(theme) }).unwrap();
                assert_eq!(png[..4], PNG, "{}", theme.id);
            }
        }
    }

    #[test]
    fn every_font_renders() {
        for f in fonts::FONTS.iter() {
            let png = png(&Options { font: Some(f.id), line_numbers: Some(true), ..opts(&THEMES[0]) }).unwrap();
            assert_eq!(png[..4], PNG, "{}", f.id);
        }
    }

    #[test]
    fn code_is_colored_by_scope() {
        let (svg, ..) = svg(&opts(crate::theme::find("candy").unwrap())).unwrap();
        // candy dark: keyword #FF659C, string #DFD473.
        assert!(svg.contains("#ff659c"), "keyword color");
        assert!(svg.contains("#dfd473"), "string color");
    }

    #[test]
    fn brick_uses_the_docs_palette() {
        let (svg, ..) = svg(&opts(crate::theme::find("brick").unwrap())).unwrap();
        // Dark: keywords in the accent #DA916E, strings muted #A5A59C, the rest ink #F3F3EE.
        for c in ["#da916e", "#a5a59c", "#f3f3ee"] {
            assert!(svg.contains(c), "{c}");
        }
        assert!(!svg.contains(r#"rx="18""#), "the docs window has square corners");
    }

    #[test]
    fn ranges_parse_and_refuse_bad_input() {
        assert_eq!(parse_ranges("2,5-7"), Ok(vec![(2, 2), (5, 7)]));
        assert_eq!(parse_ranges("1-999999999"), Ok(vec![(1, 999_999_999)]));
        for bad in ["0", "5-3", "x", ""] {
            assert!(parse_ranges(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn languages_resolve_by_id_and_extension() {
        for lang in ["ts", "tsx", "typescript", "js", "bash", "sh", "json", "rust", "rs", "python", "go", "sql", "yaml", "md"] {
            assert!(syntax(lang).is_some(), "{lang}");
        }
        assert!(syntax("not-a-language").is_none());
    }
}
