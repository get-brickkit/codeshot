//! A window's look as data: looks/*.json, read here into the `Style` and shapes the renderer draws.
//! A look may `extends` another built-in look; objects merge key by key and arrays replace.
//! Colors, in a look file, are one of: a CSS color string; "fg"; "theme:--var"; a name from the
//! look's `colors`; {"alpha": [c, a]}; or an array of colors, of which the first that resolves wins.
//! An object with just the keys "dark" and "light" stands for the one that fits the mode, anywhere.

use crate::color::{self, Rgba};
use crate::expr::{Expr, Template};
use crate::fonts;
use crate::frames::{Background, Geom, Label, Look, Style};
use crate::theme::Theme;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use base64::Engine;
use std::fmt::Write;

/// Built-in looks by id, as the files of looks/.
macro_rules! looks {
    ($($id:literal),*) => { [$(($id, include_str!(concat!("../looks/", $id, ".json")))),*] };
}

pub const BUILTIN: [(&str, &str); 24] = looks![
    "rayso", "brick", "vercel", "auth0", "aws", "bitmap", "browserbase", "clerk", "cloudflare", "e2b", "elevenlabs",
    "firecrawl", "gemini", "ice", "mintlify", "noir", "nuxt", "openai", "prisma", "resend", "stripe", "supabase",
    "tailwind", "triggerdev"
];

macro_rules! assets {
    ($($name:literal),*) => { [$(($name, include_bytes!(concat!("../assets/rayso/", $name)) as &[u8])),*] };
}

/// The files of assets/rayso that a look may name.
const ASSETS: [(&str, &[u8]); 12] = assets![
    "clerk-pattern.svg", "distortion.webp", "e2b-rocks.svg", "firecrawl-ascii.txt", "manifesto.png",
    "mintlify-pattern-dark.svg", "mintlify-pattern-light.svg", "resend-resend-pattern-dark.webp",
    "resend-resend-pattern-light.webp", "stars.svg", "tailwind-beams.webp", "triggerdev-pattern.svg"
];

fn asset(name: &str) -> Result<&'static [u8], String> {
    ASSETS.iter().find(|(n, _)| *n == name).map(|(_, b)| *b).ok_or_else(|| format!("unknown asset \"{name}\""))
}

pub fn has(id: &str) -> bool {
    BUILTIN.iter().any(|(i, _)| *i == id)
}

/// Merges `over` into `base`: objects key by key, anything else replaces.
pub fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(b), Value::Object(o)) => {
            for (k, v) in o {
                match b.get_mut(&k) {
                    Some(x) => merge(x, v),
                    None => {
                        b.insert(k, v);
                    }
                }
            }
        }
        (b, o) => *b = o,
    }
}

/// `v` with its `extends` chain merged in. `name` is the file, for errors.
fn flatten(name: &str, mut v: Value, depth: usize) -> Result<Value, String> {
    let Some(ext) = v.as_object_mut().and_then(|o| o.remove("extends")) else { return Ok(v) };
    let id = ext.as_str().ok_or_else(|| format!("{name}: \"extends\" must be a look id"))?;
    let src = BUILTIN.iter().find(|(i, _)| *i == id).ok_or_else(|| format!("{name}: no built-in look \"{id}\""))?.1;
    if depth > 8 {
        return Err(format!("{name}: \"extends\" goes round in a circle"));
    }
    let file = format!("looks/{id}.json");
    let mut base = flatten(&file, serde_json::from_str(src).map_err(|e| format!("{file}: {e}"))?, depth + 1)?;
    merge(&mut base, v);
    Ok(base)
}

/// Replaces each object that has just the keys "dark" and "light" by the one for the mode.
fn select(v: &mut Value, dark: bool) {
    match v {
        Value::Object(o) if o.len() == 2 && o.contains_key("dark") && o.contains_key("light") => {
            *v = o.remove(if dark { "dark" } else { "light" }).unwrap_or(Value::Null);
            select(v, dark);
        }
        Value::Object(o) => o.values_mut().for_each(|x| select(x, dark)),
        Value::Array(a) => a.iter_mut().for_each(|x| select(x, dark)),
        _ => {}
    }
}

/// Builds the look in `v` (a look file's JSON) for a theme and mode.
pub fn build(name: &str, v: Value, theme: &Theme, dark: bool) -> Result<Look, String> {
    let mut v = flatten(name, v, 0)?;
    select(&mut v, dark);
    let data: Data = serde_json::from_value(v).map_err(|e| format!("{name}: {e}"))?;
    data.look(theme, dark).map_err(|e| format!("{name}: {e}"))
}

pub fn builtin(id: &str, theme: &Theme, dark: bool) -> Result<Look, String> {
    let file = format!("looks/{id}.json");
    let src = BUILTIN.iter().find(|(i, _)| *i == id).ok_or_else(|| format!("no built-in look \"{id}\""))?.1;
    build(&file, serde_json::from_str(src).map_err(|e| format!("{file}: {e}"))?, theme, dark)
}

#[derive(Deserialize, Clone, Debug)]
#[serde(untagged)]
enum Color {
    Name(String),
    Alpha { alpha: (Box<Color>, f32) },
    First(Vec<Color>),
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Bg {
    Name(String),
    Solid { solid: Color },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Data {
    background: Bg,
    window: Window,
    bar: Bar,
    title: Title,
    label: Option<LabelData>,
    code: Code,
    #[serde(default)]
    colors: HashMap<String, Color>,
    #[serde(default)]
    under: Vec<RawShape>,
    #[serde(default)]
    over: Vec<RawShape>,
}

#[derive(Deserialize)]
struct Window {
    radius: f32,
    fill: Color,
    rings: Vec<(f32, f32, Color)>,
    shadows: Vec<(f32, f32, f32, Color)>,
    shadows_without_background: bool,
}

#[derive(Deserialize)]
struct Bar {
    height: f32,
    cy: f32,
    rule: Option<Color>,
    dots: Dots,
}

#[derive(Deserialize)]
struct Dots {
    r: f32,
    x: f32,
    step: f32,
    color: Color,
}

#[derive(Deserialize)]
struct Title {
    mono: bool,
    size: f32,
    spacing: f32,
    show: bool,
    color: Color,
    x: Option<f32>,
}

#[derive(Deserialize)]
struct LabelData {
    font: Option<String>,
    size: f32,
    inset: f32,
    cy: f32,
    color: Color,
}

#[derive(Deserialize)]
struct Code {
    size: f32,
    line: f32,
    /// Top, left and right, bottom.
    pad: [f32; 3],
    highlight_bg: Color,
    highlight_bar: Color,
    line_number: Option<Color>,
    dim_others: Option<f32>,
}

/// A fill or stroke: a color, or a gradient or pattern that follows the window's geometry.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawPaint {
    Linear { linear: RawLinear },
    Radial { radial: RawRadial },
    Pattern { pattern: RawPattern },
    Color(Color),
}

#[derive(Deserialize)]
struct RawLinear {
    from: Option<[Expr; 2]>,
    to: Option<[Expr; 2]>,
    angle: Option<Expr>,
    r#box: Option<[Expr; 4]>,
    stops: Vec<(Expr, Color)>,
    opacity: Option<f32>,
}

#[derive(Deserialize)]
struct RawRadial {
    center: [Expr; 2],
    radius: [Expr; 2],
    stops: Vec<(Expr, Color)>,
    opacity: Option<f32>,
}

#[derive(Deserialize)]
struct RawPattern {
    x: Expr,
    y: Expr,
    w: Expr,
    h: Expr,
    asset: Option<String>,
    shapes: Option<Vec<RawShape>>,
}

/// What rect, circle and path share.
#[derive(Deserialize)]
struct RawInk {
    fill: Option<RawPaint>,
    stroke: Option<RawPaint>,
    stroke_width: Option<Expr>,
    dash: Option<[Expr; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawShape {
    when: Option<Expr>,
    rect: Option<RawRect>,
    circle: Option<RawCircle>,
    path: Option<RawPath>,
    image: Option<RawImage>,
    text: Option<RawText>,
    group: Option<RawGroup>,
}

#[derive(Deserialize)]
struct RawRect {
    x: Expr,
    y: Expr,
    w: Expr,
    h: Expr,
    r: Option<Expr>,
    #[serde(flatten)]
    ink: RawInk,
}

#[derive(Deserialize)]
struct RawCircle {
    x: Expr,
    y: Expr,
    r: Expr,
    #[serde(flatten)]
    ink: RawInk,
}

#[derive(Deserialize)]
struct RawPath {
    d: Template,
    #[serde(default)]
    evenodd: bool,
    #[serde(flatten)]
    ink: RawInk,
}

#[derive(Deserialize)]
struct RawImage {
    asset: String,
    x: Expr,
    y: Expr,
    w: Expr,
    h: Expr,
    fit: Option<String>,
}

#[derive(Deserialize)]
struct RawText {
    asset: Option<String>,
    text: Option<String>,
    font: Option<String>,
    x: Expr,
    y: Expr,
    w: Option<Expr>,
    size: Expr,
    align: Option<String>,
    fill: RawPaint,
}

#[derive(Deserialize)]
struct RawGroup {
    #[serde(default)]
    children: Vec<RawShape>,
    transform: Option<Template>,
    opacity: Option<Expr>,
    blur: Option<Expr>,
    blur_region: Option<[Expr; 4]>,
    clip: Option<Box<RawShape>>,
    mask: Option<Box<RawShape>>,
}

/// A shape with its colors resolved; its numbers wait for the window's geometry.
pub struct Shape {
    when: Option<Expr>,
    kind: Kind,
}

enum Kind {
    Rect { x: Expr, y: Expr, w: Expr, h: Expr, r: Option<Expr>, ink: Ink },
    Circle { x: Expr, y: Expr, r: Expr, ink: Ink },
    Path { d: Template, evenodd: bool, ink: Ink },
    Image { data: &'static [u8], mime: &'static str, x: Expr, y: Expr, w: Expr, h: Expr, fit: &'static str },
    Text { lines: Vec<String>, font: &'static fonts::Font, x: Expr, y: Expr, w: Option<Expr>, size: Expr, center: bool, fill: Paint },
    Group { children: Vec<Shape>, transform: Option<Template>, opacity: Option<Expr>, blur: Option<Expr>, blur_region: Option<[Expr; 4]>, clip: Option<Box<Shape>>, mask: Option<Box<Shape>> },
}

struct Ink {
    fill: Option<Paint>,
    stroke: Option<Paint>,
    stroke_width: Option<Expr>,
    dash: Option<[Expr; 2]>,
}

enum Paint {
    Solid(Rgba),
    Linear { line: Line, stops: Vec<(Expr, Rgba)>, opacity: Option<f32> },
    Radial { center: [Expr; 2], radius: [Expr; 2], stops: Vec<(Expr, Rgba)>, opacity: Option<f32> },
    Pattern { x: Expr, y: Expr, w: Expr, h: Expr, content: Content },
}

enum Line {
    Points([Expr; 2], [Expr; 2]),
    /// A CSS angle across a box (the canvas when None).
    Angle(Expr, Option<[Expr; 4]>),
}

enum Content {
    Svg(&'static str),
    Shapes(Vec<Shape>),
}

struct Ctx<'a> {
    theme: &'a Theme,
    dark: bool,
    names: &'a HashMap<String, Color>,
}

impl Ctx<'_> {
    fn resolve(&self, c: &Color, depth: usize) -> Result<Option<Rgba>, String> {
        if depth > 8 {
            return Err("a color name refers to itself".into());
        }
        Ok(match c {
            Color::Name(s) => match s.strip_prefix("theme:") {
                Some(var) => self.theme.color(self.dark, var),
                None if s == "fg" => Some(self.theme.foreground(self.dark)),
                None => match self.names.get(s) {
                    Some(c) => self.resolve(c, depth + 1)?,
                    None => Some(color::parse(s).ok_or_else(|| format!("bad color \"{s}\""))?),
                },
            },
            Color::Alpha { alpha: (c, a) } => self.resolve(c, depth)?.map(|c| Rgba { a: *a, ..c }),
            Color::First(list) => {
                for c in list {
                    if let Some(rgba) = self.resolve(c, depth)? {
                        return Ok(Some(rgba));
                    }
                }
                None
            }
        })
    }

    fn color(&self, c: &Color) -> Result<Rgba, String> {
        self.resolve(c, 0)?.ok_or_else(|| format!("no color resolves from {c:?}"))
    }

    fn stops(&self, stops: &[(Expr, Color)]) -> Result<Vec<(Expr, Rgba)>, String> {
        stops.iter().map(|(at, c)| Ok((at.clone(), self.color(c)?))).collect()
    }

    fn paint(&self, p: &RawPaint) -> Result<Paint, String> {
        Ok(match p {
            RawPaint::Color(c) => Paint::Solid(self.color(c)?),
            RawPaint::Linear { linear: l } => {
                let line = match (&l.from, &l.to, &l.angle) {
                    (Some(a), Some(b), None) => Line::Points(a.clone(), b.clone()),
                    (None, None, Some(deg)) => Line::Angle(deg.clone(), l.r#box.clone()),
                    _ => return Err("a linear gradient has \"from\" and \"to\", or \"angle\"".into()),
                };
                Paint::Linear { line, stops: self.stops(&l.stops)?, opacity: l.opacity }
            }
            RawPaint::Radial { radial: r } => Paint::Radial { center: r.center.clone(), radius: r.radius.clone(), stops: self.stops(&r.stops)?, opacity: r.opacity },
            RawPaint::Pattern { pattern: p } => {
                let content = match (&p.asset, &p.shapes) {
                    (Some(a), None) => {
                        let svg = std::str::from_utf8(asset(a)?).map_err(|_| format!("asset \"{a}\" is not text"))?;
                        Content::Svg(svg.split_once('>').and_then(|(_, r)| r.rsplit_once("</svg>")).map_or("", |(b, _)| b))
                    }
                    (None, Some(list)) => Content::Shapes(self.shapes(list)?),
                    _ => return Err("a pattern has \"asset\" or \"shapes\"".into()),
                };
                Paint::Pattern { x: p.x.clone(), y: p.y.clone(), w: p.w.clone(), h: p.h.clone(), content }
            }
        })
    }

    fn ink(&self, i: &RawInk) -> Result<Ink, String> {
        Ok(Ink {
            fill: i.fill.as_ref().map(|p| self.paint(p)).transpose()?,
            stroke: i.stroke.as_ref().map(|p| self.paint(p)).transpose()?,
            stroke_width: i.stroke_width.clone(),
            dash: i.dash.clone(),
        })
    }

    fn shapes(&self, list: &[RawShape]) -> Result<Vec<Shape>, String> {
        list.iter().map(|s| self.shape(s)).collect()
    }

    fn shape(&self, s: &RawShape) -> Result<Shape, String> {
        let kind = match (&s.rect, &s.circle, &s.path, &s.image, &s.text, &s.group) {
            (Some(r), None, None, None, None, None) => Kind::Rect { x: r.x.clone(), y: r.y.clone(), w: r.w.clone(), h: r.h.clone(), r: r.r.clone(), ink: self.ink(&r.ink)? },
            (None, Some(c), None, None, None, None) => Kind::Circle { x: c.x.clone(), y: c.y.clone(), r: c.r.clone(), ink: self.ink(&c.ink)? },
            (None, None, Some(p), None, None, None) => Kind::Path { d: p.d.clone(), evenodd: p.evenodd, ink: self.ink(&p.ink)? },
            (None, None, None, Some(i), None, None) => {
                let mime = match i.asset.rsplit('.').next() {
                    Some("png") => "image/png",
                    Some("webp") => "image/webp",
                    Some("svg") => "image/svg+xml",
                    _ => return Err(format!("\"{}\" is not an image", i.asset)),
                };
                let fit = match i.fit.as_deref() {
                    None | Some("contain") => "",
                    Some("fill") => r#"preserveAspectRatio="none""#,
                    Some("cover") => r#"preserveAspectRatio="xMidYMid slice""#,
                    Some(f) => return Err(format!("image fit \"{f}\" is not contain, fill or cover")),
                };
                Kind::Image { data: asset(&i.asset)?, mime, x: i.x.clone(), y: i.y.clone(), w: i.w.clone(), h: i.h.clone(), fit }
            }
            (None, None, None, None, Some(t), None) => {
                let src = match (&t.asset, &t.text) {
                    (Some(a), None) => String::from_utf8_lossy(asset(a)?).into_owned(),
                    (None, Some(s)) => s.clone(),
                    _ => return Err("text has \"asset\" or \"text\"".into()),
                };
                let font = match &t.font {
                    Some(id) => fonts::find(id).ok_or_else(|| format!("unknown font \"{id}\""))?,
                    None => &fonts::FONTS[0],
                };
                let center = match t.align.as_deref() {
                    None | Some("start") => false,
                    Some("center") => true,
                    Some(a) => return Err(format!("text align \"{a}\" is not start or center")),
                };
                if center && t.w.is_none() {
                    return Err("centered text needs \"w\"".into());
                }
                let lines = src.lines().map(str::to_string).collect();
                Kind::Text { lines, font, x: t.x.clone(), y: t.y.clone(), w: t.w.clone(), size: t.size.clone(), center, fill: self.paint(&t.fill)? }
            }
            (None, None, None, None, None, Some(g)) => {
                let mask = g.mask.as_deref().map(|m| self.shape(m)).transpose()?;
                if mask.as_ref().is_some_and(|m| !matches!(m.kind, Kind::Rect { .. })) {
                    return Err("a group's mask is a rect".into());
                }
                Kind::Group {
                    children: self.shapes(&g.children)?,
                    transform: g.transform.clone(),
                    opacity: g.opacity.clone(),
                    blur: g.blur.clone(),
                    blur_region: g.blur_region.clone(),
                    clip: g.clip.as_deref().map(|c| self.shape(c).map(Box::new)).transpose()?,
                    mask: mask.map(Box::new),
                }
            }
            _ => return Err("a shape has one of \"rect\", \"circle\", \"path\", \"image\", \"text\" or \"group\"".into()),
        };
        Ok(Shape { when: s.when.clone(), kind })
    }
}

impl Data {
    fn look(&self, theme: &Theme, dark: bool) -> Result<Look, String> {
        let cx = Ctx { theme, dark, names: &self.colors };
        let (w, b, t, c) = (&self.window, &self.bar, &self.title, &self.code);
        let opt = |c: &Option<Color>| c.as_ref().map(|c| cx.color(c)).transpose();
        let label = self
            .label
            .as_ref()
            .map(|l| {
                let font = match &l.font {
                    Some(id) => Some(fonts::find(id).ok_or_else(|| format!("unknown font \"{id}\""))?.id),
                    None => None,
                };
                Ok::<_, String>(Label { font, size: l.size, inset: l.inset, cy: l.cy, color: cx.color(&l.color)? })
            })
            .transpose()?;
        let style = Style {
            radius: w.radius,
            font_size: c.size,
            line: c.line,
            bar: b.height,
            bar_cy: b.cy,
            bar_rule: opt(&b.rule)?,
            dot_r: b.dots.r,
            dot_x: b.dots.x,
            dot_step: b.dots.step,
            dot_color: cx.color(&b.dots.color)?,
            title_mono: t.mono,
            title_size: t.size,
            title_spacing: t.spacing,
            show_title: t.show,
            title_color: cx.color(&t.color)?,
            title_x: t.x,
            pad_top: c.pad[0],
            pad_x: c.pad[1],
            pad_bottom: c.pad[2],
            window: cx.color(&w.fill)?,
            rings: w.rings.iter().map(|(o, width, c)| Ok((*o, *width, cx.color(c)?))).collect::<Result<_, String>>()?,
            shadows: w.shadows.iter().map(|(dy, blur, spread, c)| Ok((*dy, *blur, *spread, cx.color(c)?))).collect::<Result<_, String>>()?,
            highlight_bg: cx.color(&c.highlight_bg)?,
            highlight_bar: cx.color(&c.highlight_bar)?,
            line_number: opt(&c.line_number)?,
            label,
            dim_others: c.dim_others,
            shadows_without_background: w.shadows_without_background,
        };
        let background = match &self.background {
            Bg::Name(n) => match n.as_str() {
                "gradient" => Background::Gradient,
                "dither" => Background::Dither,
                "none" => Background::Custom,
                _ => return Err(format!("unknown background \"{n}\"")),
            },
            Bg::Solid { solid } => Background::Solid(cx.color(solid)?),
        };
        Ok(Look { style, background, under: cx.shapes(&self.under)?, over: cx.shapes(&self.over)? })
    }
}

/// Writes shapes as SVG for one window; gradients, clips and the like are written just before the element that uses them.
struct Painter<'a> {
    g: &'a Geom<'a>,
    prefix: &'a str,
    n: usize,
    out: String,
}

/// The SVG of `shapes` in the window `g`. `prefix` starts the ids of what they define, to keep two lists apart.
pub fn draw(shapes: &[Shape], g: &Geom, prefix: &str) -> String {
    let mut p = Painter { g, prefix, n: 0, out: String::new() };
    p.shapes(shapes);
    p.out
}

impl Painter<'_> {
    fn id(&mut self) -> String {
        self.n += 1;
        format!("{}{}", self.prefix, self.n)
    }

    fn shapes(&mut self, list: &[Shape]) {
        for sh in list.iter().filter(|sh| sh.when.as_ref().is_none_or(|e| e.eval(self.g) != 0.0)) {
            self.shape(sh);
        }
    }

    fn stops(&mut self, stops: &[(Expr, Rgba)]) {
        for (at, c) in stops {
            let _ = write!(self.out, r#"<stop offset="{}" {}/>"#, at.eval(self.g), c.stop());
        }
    }

    /// The `fill="..."` or `stroke="..."` of a paint, after writing what it needs.
    fn paint(&mut self, p: &Paint, attr: &str) -> String {
        let g = self.g;
        let opacity = |o: &Option<f32>| o.map_or(String::new(), |o| format!(r#" {attr}-opacity="{o}""#));
        match p {
            Paint::Solid(c) => if attr == "fill" { c.fill() } else { c.stroke() },
            Paint::Linear { line, stops, opacity: o } => {
                let id = self.id();
                let (x1, y1, x2, y2) = match line {
                    Line::Points([x1, y1], [x2, y2]) => (x1.eval(g), y1.eval(g), x2.eval(g), y2.eval(g)),
                    Line::Angle(deg, b) => {
                        let [x, y, w, h] = b.as_ref().map_or([0.0, 0.0, g.w, g.h], |b| b.each_ref().map(|e| e.eval(g)));
                        // CSS linear-gradient: the line runs at the angle from "to top", long enough to reach the corners.
                        let (sin, cos) = deg.eval(g).to_radians().sin_cos();
                        let half = (w * sin.abs() + h * cos.abs()) / 2.0;
                        let (cx, cy, dx, dy) = (x + w / 2.0, y + h / 2.0, sin * half, -cos * half);
                        (cx - dx, cy - dy, cx + dx, cy + dy)
                    }
                };
                let _ = write!(self.out, r#"<defs><linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">"#);
                self.stops(stops);
                self.out.push_str("</linearGradient></defs>");
                format!(r##"{attr}="url(#{id})"{}"##, opacity(o))
            }
            Paint::Radial { center, radius, stops, opacity: o } => {
                let id = self.id();
                let _ = write!(
                    self.out,
                    r#"<defs><radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="0" cy="0" r="1" gradientTransform="translate({} {}) scale({} {})">"#,
                    center[0].eval(g), center[1].eval(g), radius[0].eval(g), radius[1].eval(g)
                );
                self.stops(stops);
                self.out.push_str("</radialGradient></defs>");
                format!(r##"{attr}="url(#{id})"{}"##, opacity(o))
            }
            Paint::Pattern { x, y, w, h, content } => {
                let id = self.id();
                let _ = write!(self.out, r#"<defs><pattern id="{id}" patternUnits="userSpaceOnUse" x="{}" y="{}" width="{}" height="{}">"#, x.eval(g), y.eval(g), w.eval(g), h.eval(g));
                match content {
                    Content::Svg(body) => self.out.push_str(body),
                    Content::Shapes(list) => self.shapes(list),
                }
                self.out.push_str("</pattern></defs>");
                format!(r##"{attr}="url(#{id})""##)
            }
        }
    }

    /// The fill, stroke and dashes of an element; no fill draws none.
    fn ink(&mut self, ink: &Ink) -> String {
        let mut a = ink.fill.as_ref().map_or(r#"fill="none""#.to_string(), |p| self.paint(p, "fill"));
        if let Some(p) = &ink.stroke {
            a += &format!(" {}", self.paint(p, "stroke"));
        }
        if let Some(w) = &ink.stroke_width {
            let _ = write!(a, r#" stroke-width="{}""#, w.eval(self.g));
        }
        if let Some([on, off]) = &ink.dash {
            let _ = write!(a, r#" stroke-dasharray="{} {}""#, on.eval(self.g), off.eval(self.g));
        }
        a
    }

    fn shape(&mut self, sh: &Shape) {
        let g = self.g;
        match &sh.kind {
            Kind::Rect { x, y, w, h, r, ink } => {
                let a = self.ink(ink);
                let rx = r.as_ref().map_or(String::new(), |r| format!(r#" rx="{}""#, r.eval(g)));
                let _ = write!(self.out, r#"<rect x="{}" y="{}" width="{}" height="{}"{rx} {a}/>"#, x.eval(g), y.eval(g), w.eval(g), h.eval(g));
            }
            Kind::Circle { x, y, r, ink } => {
                let a = self.ink(ink);
                let _ = write!(self.out, r#"<circle cx="{}" cy="{}" r="{}" {a}/>"#, x.eval(g), y.eval(g), r.eval(g));
            }
            Kind::Path { d, evenodd, ink } => {
                let a = self.ink(ink);
                let rule = if *evenodd { r#" fill-rule="evenodd" clip-rule="evenodd""# } else { "" };
                let _ = write!(self.out, r#"<path d="{}"{rule} {a}/>"#, d.eval(g));
            }
            Kind::Image { data, mime, x, y, w, h, fit } => {
                let b64 = base64::engine::general_purpose::STANDARD.encode(data);
                let _ = write!(self.out, r#"<image x="{}" y="{}" width="{}" height="{}" href="data:{mime};base64,{b64}" {fit}/>"#, x.eval(g), y.eval(g), w.eval(g), h.eval(g));
            }
            Kind::Text { lines, font, x, y, w, size, center, fill } => {
                let a = self.paint(fill, "fill");
                let (x, y, size) = (x.eval(g), y.eval(g), size.eval(g));
                let face = font.face(false);
                let cell = fonts::advance(&face, '0', size);
                let m = fonts::metrics(&face, size);
                let mut d = String::new();
                for (i, line) in lines.iter().enumerate() {
                    let left = match w {
                        Some(w) if *center => x + (w.eval(g) - line.chars().count() as f32 * cell) / 2.0,
                        _ => x,
                    };
                    let baseline = y + (i as f32 + 0.5) * size + (m.ascent + m.descent) / 2.0;
                    fonts::text(&mut d, &face, line, left, baseline, size, 0.0);
                }
                let _ = write!(self.out, r#"<path d="{d}" {a}/>"#);
            }
            Kind::Group { children, transform, opacity, blur, blur_region, clip, mask } => {
                let mut a = String::new();
                if let Some(c) = clip {
                    let id = self.id();
                    let _ = write!(self.out, r#"<defs><clipPath id="{id}">"#);
                    self.shape(c);
                    self.out.push_str("</clipPath></defs>");
                    let _ = write!(a, r##" clip-path="url(#{id})""##);
                }
                if let Some(m) = mask
                    && let Kind::Rect { x, y, w, h, .. } = &m.kind
                {
                    let id = self.id();
                    let _ = write!(self.out, r#"<defs><mask id="{id}" maskUnits="userSpaceOnUse" x="{}" y="{}" width="{}" height="{}">"#, x.eval(g), y.eval(g), w.eval(g), h.eval(g));
                    self.shape(m);
                    self.out.push_str("</mask></defs>");
                    let _ = write!(a, r##" mask="url(#{id})""##);
                }
                if let Some(std) = blur {
                    let id = self.id();
                    let [x, y, w, h] = blur_region.as_ref().map_or([-g.w, -g.h, 3.0 * g.w, 3.0 * g.h], |r| r.each_ref().map(|e| e.eval(g)));
                    let _ = write!(
                        self.out,
                        r#"<defs><filter id="{id}" filterUnits="userSpaceOnUse" x="{x}" y="{y}" width="{w}" height="{h}"><feGaussianBlur stdDeviation="{}"/></filter></defs>"#,
                        std.eval(g)
                    );
                    let _ = write!(a, r##" filter="url(#{id})""##);
                }
                if let Some(o) = opacity {
                    let _ = write!(a, r#" opacity="{}""#, o.eval(g));
                }
                if let Some(t) = transform {
                    let _ = write!(a, r#" transform="{}""#, t.eval(g));
                }
                let _ = write!(self.out, "<g{a}>");
                self.shapes(children);
                self.out.push_str("</g>");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frames::Title as DrawnTitle;
    use crate::theme::THEMES;

    fn geom(background: bool) -> Geom<'static> {
        let title = Some(DrawnTitle { text: "a.ts", x: 10.0, baseline: 20.0, w: 30.0, size: 12.0 });
        Geom { title, dark: true, background, w: 500.0, h: 300.0, padding: 64.0, wx: 64.0, wy: 64.0, win_w: 372.0, win_h: 172.0 }
    }

    #[test]
    fn every_built_in_look_loads_and_draws() {
        for (id, _) in BUILTIN {
            for theme in THEMES.iter() {
                for dark in [true, false] {
                    let look = builtin(id, theme, dark).unwrap_or_else(|e| panic!("{id} on {}: {e}", theme.id));
                    for bg in [true, false] {
                        draw(&look.under, &geom(bg), "u");
                        draw(&look.over, &geom(bg), "o");
                    }
                }
            }
        }
    }

    #[test]
    fn vercel_gridlines_follow_a_wide_window() {
        let look = builtin("vercel", &THEMES[1], true).unwrap();
        assert!(draw(&look.under, &geom(true), "u").contains(r#"width="1200" height="1""#));
        let wide = Geom { win_w: 2000.0, ..geom(true) };
        assert!(draw(&look.under, &wide, "u").contains(r#"width="2300" height="1""#));
        assert_eq!(draw(&look.under, &geom(false), "u"), "");
    }

    #[test]
    fn gridlines_of_triggerdev_and_elevenlabs_follow_a_wide_window() {
        let wide = Geom { win_w: 2000.0, ..geom(true) };
        for (id, i) in [("triggerdev", 1), ("elevenlabs", 1)] {
            let look = builtin(id, &THEMES[i], true).unwrap();
            let svg = draw(if id == "triggerdev" { &look.over } else { &look.under }, &wide, "x");
            assert!(svg.contains(r#"width="2300" height="1""#), "{id}");
        }
    }

    #[test]
    fn dark_and_light_objects_pick_the_mode() {
        let v = serde_json::json!({ "extends": "rayso", "window": { "radius": { "dark": 3, "light": 9 } } });
        assert_eq!(build("t.json", v.clone(), &THEMES[0], true).unwrap().style.radius, 3.0);
        assert_eq!(build("t.json", v, &THEMES[0], false).unwrap().style.radius, 9.0);
    }

    #[test]
    fn extends_merges_objects_and_replaces_arrays() {
        let v = serde_json::json!({ "extends": "rayso", "window": { "radius": 4, "shadows": [] } });
        let look = build("test.json", v, &THEMES[0], true).unwrap();
        assert_eq!(look.style.radius, 4.0);
        assert!(look.style.shadows.is_empty());
        assert_eq!(look.style.rings.len(), 2, "rings kept from rayso");
    }

    #[test]
    fn mistakes_name_the_file_and_the_expression() {
        let bad = |v: Value| build("my.json", v, &THEMES[0], true).err().unwrap();
        let shape = |expr: &str| serde_json::json!({ "extends": "rayso", "under": [{ "rect": { "x": expr, "y": 0, "w": 1, "h": 1, "fill": "fg" } }] });
        let e = bad(shape("wx + nope"));
        assert!(e.contains("my.json") && e.contains("wx + nope") && e.contains("nope"), "{e}");
        assert!(bad(serde_json::json!({ "extends": "nope" })).contains("my.json"));
        assert!(bad(serde_json::json!({ "extends": "rayso", "bar": { "rule": "not-a-color" } })).contains("not-a-color"));
    }
}
