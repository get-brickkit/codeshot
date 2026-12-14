//! Lays out a ray.so-style window as SVG and rasterizes it with resvg.
//! Sizes follow ray.so's CSS: 15px code on a 22.5px line, an 18px-radius window, 14px controls.

use crate::color::{self, Rgba};
use crate::fonts::{self, Font};
use crate::theme::Theme;
use std::fmt::Write;
use std::sync::LazyLock;
use syntect::easy::HighlightLines;
use syntect::highlighting::FontStyle;
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

pub const PADDINGS: [u32; 4] = [16, 32, 64, 128];
const FONT_SIZE: f32 = 15.0;
const LINE: f32 = 22.5;
const LETTER_SPACING: f32 = 0.1;
const RADIUS: f32 = 18.0;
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

struct Frame {
    bg: Rgba,
    control: Rgba,
    title: Rgba,
    shadow_border: Rgba,
    highlight_border: Rgba,
}

// ray.so app/globals.css.
const DARK: Frame = Frame {
    bg: Rgba::hex(0, 0, 0, 0.75),
    control: Rgba::hex(255, 255, 255, 0.2),
    title: Rgba::hex(255, 255, 255, 0.6),
    shadow_border: Rgba::hex(0, 0, 0, 0.8),
    highlight_border: Rgba::hex(255, 255, 255, 0.3),
};
const LIGHT: Frame = Frame {
    bg: Rgba::hex(255, 255, 255, 0.75),
    control: Rgba::hex(0, 0, 0, 0.2),
    title: Rgba::hex(0, 0, 0, 0.6),
    shadow_border: Rgba::hex(0, 0, 0, 0.1),
    highlight_border: Rgba::hex(255, 255, 255, 0.75),
};

pub fn svg(o: &Options) -> Result<(String, f32, f32), String> {
    let theme = o.theme;
    let dark = theme.is_dark(o.dark);
    let fg = theme.foreground(dark);
    let frame = if dark { &DARK } else { &LIGHT };
    // Themes may name a font that isn't built in (Söhne Mono is commercial).
    let font: &Font = o.font.or(theme.font.as_deref()).and_then(fonts::find).unwrap_or(&fonts::FONTS[0]);
    let (regular, bold) = (font.face(false), font.face(true));
    let m = fonts::metrics(&regular, FONT_SIZE);
    let adv = fonts::advance(&regular, '0', FONT_SIZE) + LETTER_SPACING;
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
    let title_w = o.title.map_or(0.0, |t| fonts::width(&fonts::INTER, t, 12.0, 0.32));
    let content_w = (gutter + cols as f32 * adv).max(title_w + 2.0 * 92.0 - 32.0).max(28.0 * adv);
    let (win_w, win_h) = (16.0 + content_w + 16.0, 10.0 + 24.0 + 16.0 + lines.len() as f32 * LINE + 21.0);
    let (w, h) = (win_w + 2.0 * p, win_h + 2.0 * p);
    let (wx, wy) = (p, p);

    let mut s = String::new();
    let _ = write!(s, r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">"#);

    if o.background {
        let from = color::parse(&theme.background.from).ok_or("bad theme background")?;
        let to = color::parse(&theme.background.to).ok_or("bad theme background")?;
        // CSS linear-gradient(140deg): the line runs at 140° from "to top", long enough to reach the corners.
        let (sin, cos) = 140f32.to_radians().sin_cos();
        let half = (w * sin.abs() + h * cos.abs()) / 2.0;
        let (cx, cy, dx, dy) = (w / 2.0, h / 2.0, sin * half, -cos * half);
        let _ = write!(
            s,
            r#"<defs><linearGradient id="bg" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}"><stop offset="0" {}/><stop offset="1" {}/></linearGradient>"#,
            cx - dx, cy - dy, cx + dx, cy + dy, from.stop(), to.stop()
        );
        // A box-shadow is not drawn under its box, so the shadows are masked to outside the window.
        let _ = write!(
            s,
            r#"<mask id="outside" maskUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><rect width="{w}" height="{h}" fill="white"/><rect x="{wx}" y="{wy}" width="{win_w}" height="{win_h}" rx="{RADIUS}" fill="black"/></mask>"#
        );
        let shadows = [(12.0, 10.0, 0.06), (41.8, 33.4, 0.086), (100.0, 80.0, 0.12)];
        for (i, (_, blur, _)) in shadows.iter().enumerate() {
            let _ = write!(
                s,
                r#"<filter id="s{i}" filterUnits="userSpaceOnUse" x="0" y="0" width="{w}" height="{h}"><feGaussianBlur stdDeviation="{}"/></filter>"#,
                blur / 2.0
            );
        }
        let _ = write!(s, r#"</defs><rect width="{w}" height="{h}" fill="url(#bg)"/><g mask="url(#outside)">"#);
        for (i, (dy, _, a)) in shadows.iter().enumerate() {
            let _ = write!(
                s,
                r##"<rect x="{wx}" y="{}" width="{win_w}" height="{win_h}" rx="{RADIUS}" fill="#000" fill-opacity="{a}" filter="url(#s{i})"/>"##,
                wy + dy
            );
        }
        s.push_str("</g>");
    }

    // Window: fill, then ray.so's two rings (1px highlight, 0.5px more of shadow border) outside it.
    let _ = write!(s, r#"<rect x="{wx}" y="{wy}" width="{win_w}" height="{win_h}" rx="{RADIUS}" {}/>"#, frame.bg.fill());
    for (inset, width, c) in [(0.5, 1.0, frame.highlight_border), (1.25, 0.5, frame.shadow_border)] {
        let _ = write!(
            s,
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}" fill="none" stroke-width="{width}" {}/>"#,
            wx - inset, wy - inset, win_w + 2.0 * inset, win_h + 2.0 * inset, RADIUS + inset, c.stroke()
        );
    }

    let cy = wy + 10.0 + 12.0;
    for i in 0..3 {
        let _ = write!(s, r#"<circle cx="{}" cy="{cy}" r="7" {}/>"#, wx + 16.0 + 7.0 + i as f32 * 23.0, frame.control.fill());
    }
    if let Some(title) = o.title {
        let mut d = String::new();
        let im = fonts::metrics(&fonts::INTER, 12.0);
        fonts::text(&mut d, &fonts::INTER, title, wx + (win_w - title_w) / 2.0, cy + im.cap_height / 2.0, 12.0, 0.32);
        let _ = write!(s, r#"<path d="{d}" {}/>"#, frame.title.fill());
    }

    let code_x = wx + 16.0 + gutter;
    let mark_bar = theme.color(dark, "--ray-highlight-border").unwrap_or(fg);
    let mark_bg = theme
        .color(dark, "--ray-highlight")
        .unwrap_or(if dark { Rgba::hex(255, 255, 255, 0.08) } else { Rgba::hex(0, 0, 0, 0.05) });
    for (i, tokens) in lines.iter().enumerate() {
        let top = wy + 10.0 + 24.0 + 16.0 + i as f32 * LINE;
        let baseline = top + (LINE - (m.ascent - m.descent)) / 2.0 + m.ascent;
        if o.highlight.iter().any(|&(a, b)| (a..=b).contains(&(i + 1))) {
            let _ = write!(s, r#"<rect x="{wx}" y="{top}" width="{win_w}" height="{LINE}" {}/>"#, mark_bg.fill());
            let _ = write!(s, r#"<rect x="{wx}" y="{top}" width="2" height="{LINE}" {}/>"#, mark_bar.fill());
        }
        if gutter > 0.0 {
            let n = (i + 1).to_string();
            let mut d = String::new();
            fonts::text(&mut d, &regular, &n, code_x - 20.0 - n.len() as f32 * adv, baseline, FONT_SIZE, LETTER_SPACING);
            let _ = write!(s, r#"<path d="{d}" {} opacity="0.35"/>"#, fg.fill());
        }
        let mut col = 0;
        for (style, text) in tokens {
            let face = if style.font_style.contains(FontStyle::BOLD) { &bold } else { &regular };
            let mut d = String::new();
            for c in text.trim_end_matches(['\n', '\r']).chars() {
                if !c.is_whitespace() {
                    fonts::glyph(&mut d, face, c, code_x + col as f32 * adv, baseline, FONT_SIZE);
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
        // The mark sits on the background, so its color follows the background, not the code's mode.
        let mark = if theme.prefers.as_deref() == Some("light") { Rgba::hex(0x17, 0x17, 0x16, 0.85) } else { Rgba::hex(255, 255, 255, 0.85) };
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
    resvg::render(&tree, resvg::tiny_skia::Transform::from_scale(o.scale, o.scale), &mut pixmap.as_mut());
    pixmap.encode_png().map_err(|e| format!("png: {e}"))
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
