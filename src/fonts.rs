//! Fonts built into the binary, read with skrifa, and drawing text as glyph outlines.
//!
//! Text is drawn as paths, one glyph per character, with no shaping. That keeps `===` as three
//! glyphs (ray.so turns ligatures off) and puts every character on the monospace grid.

use skrifa::instance::{LocationRef, Size};
use skrifa::metrics::GlyphMetrics;
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, GlyphId, MetadataProvider, OutlineGlyphCollection};
use std::fmt::Write;
use std::sync::LazyLock;

/// A parsed font, read in font units and scaled by hand.
pub struct Face {
    font: FontRef<'static>,
    outlines: OutlineGlyphCollection<'static>,
    widths: GlyphMetrics<'static>,
    upem: f32,
}

impl Face {
    fn parse(data: &'static [u8]) -> Self {
        let font = FontRef::new(data).expect("built-in font parses");
        Face {
            outlines: font.outline_glyphs(),
            widths: font.glyph_metrics(Size::unscaled(), LocationRef::default()),
            upem: font.metrics(Size::unscaled(), LocationRef::default()).units_per_em as f32,
            font,
        }
    }

    fn glyph(&self, c: char) -> GlyphId {
        self.font.charmap().map(c).unwrap_or(GlyphId::NOTDEF)
    }
}

pub struct Font {
    pub id: &'static str,
    regular: &'static [u8],
    bold: &'static [u8],
}

macro_rules! font {
    ($id:literal) => {
        Font {
            id: $id,
            regular: include_bytes!(concat!("../fonts/", $id, "-400.ttf")),
            bold: include_bytes!(concat!("../fonts/", $id, "-700.ttf")),
        }
    };
}

/// ray.so's font list, minus Söhne Mono, which is commercial.
pub static FONTS: [Font; 9] = [
    font!("jetbrains-mono"),
    font!("geist-mono"),
    font!("ibm-plex-mono"),
    font!("fira-code"),
    font!("roboto-mono"),
    font!("commit-mono"),
    font!("space-mono"),
    font!("source-code-pro"),
    font!("google-sans-code"),
];

pub static INTER: LazyLock<Face> = LazyLock::new(|| Face::parse(include_bytes!("../fonts/inter-500.ttf")));

pub fn find(id: &str) -> Option<&'static Font> {
    FONTS.iter().find(|f| f.id == id)
}

impl Font {
    pub fn face(&self, bold: bool) -> Face {
        Face::parse(if bold { self.bold } else { self.regular })
    }
}

/// Font-unit metrics scaled to a pixel size.
pub struct Metrics {
    pub ascent: f32,
    pub descent: f32,
    pub cap_height: f32,
}

pub fn metrics(face: &Face, size: f32) -> Metrics {
    let m = face.font.metrics(Size::new(size), LocationRef::default());
    Metrics { ascent: m.ascent, descent: m.descent, cap_height: m.cap_height.unwrap_or(m.ascent * 0.7) }
}

pub fn advance(face: &Face, c: char, size: f32) -> f32 {
    face.widths.advance_width(face.glyph(c)).unwrap_or(face.upem / 2.0) * size / face.upem
}

/// Width of `text` laid out glyph by glyph with `spacing` after each.
pub fn width(face: &Face, text: &str, size: f32, spacing: f32) -> f32 {
    text.chars().map(|c| advance(face, c, size) + spacing).sum()
}

/// Appends the outline of `c` at (`x`, `baseline`) to `d`. A missing glyph draws the font's
/// .notdef box, so it shows instead of vanishing.
pub fn glyph(d: &mut String, face: &Face, c: char, x: f32, baseline: f32, size: f32) {
    if let Some(g) = face.outlines.get(face.glyph(c)) {
        let settings = DrawSettings::unhinted(Size::unscaled(), LocationRef::default());
        let _ = g.draw(settings, &mut Path { d, x, y: baseline, scale: size / face.upem });
    }
}

/// Appends `text` starting at `x`, each glyph advancing by its own width plus `spacing`.
pub fn text(d: &mut String, face: &Face, text: &str, mut x: f32, baseline: f32, size: f32, spacing: f32) {
    for c in text.chars() {
        glyph(d, face, c, x, baseline, size);
        x += advance(face, c, size) + spacing;
    }
}

struct Path<'a> {
    d: &'a mut String,
    x: f32,
    y: f32,
    scale: f32,
}

impl Path<'_> {
    fn pt(&mut self, x: f32, y: f32) {
        let _ = write!(self.d, "{:.2} {:.2} ", self.x + x * self.scale, self.y - y * self.scale);
    }
}

impl OutlinePen for Path<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.d.push('M');
        self.pt(x, y);
    }
    fn line_to(&mut self, x: f32, y: f32) {
        self.d.push('L');
        self.pt(x, y);
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.d.push('Q');
        self.pt(x1, y1);
        self.pt(x, y);
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.d.push('C');
        self.pt(x1, y1);
        self.pt(x2, y2);
        self.pt(x, y);
    }
    fn close(&mut self) {
        self.d.push('Z');
    }
}
