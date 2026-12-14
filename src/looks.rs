//! A window's look as data: looks/*.json, read here into the `Style` and shapes the renderer draws.
//! A look may `extends` another built-in look; objects merge key by key and arrays replace.
//! Colors, in a look file, are one of: a CSS color string; "fg"; "theme:--var"; a name from the
//! look's `colors`; {"dark": c, "light": c}; {"alpha": [c, a]}; or an array of colors, of which the
//! first that resolves wins.

use crate::color::{self, Rgba};
use crate::expr::Expr;
use crate::fonts;
use crate::frames::{Background, Geom, Label, Look, Style};
use crate::theme::Theme;
use serde::Deserialize;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt::Write;

/// Built-in looks by id, as the files of looks/.
pub const BUILTIN: [(&str, &str); 3] = [
    ("rayso", include_str!("../looks/rayso.json")),
    ("brick", include_str!("../looks/brick.json")),
    ("vercel", include_str!("../looks/vercel.json")),
];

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

/// Builds the look in `v` (a look file's JSON) for a theme and mode.
pub fn build(name: &str, v: Value, theme: &Theme, dark: bool) -> Result<Look, String> {
    let data: Data = serde_json::from_value(flatten(name, v, 0)?).map_err(|e| format!("{name}: {e}"))?;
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
    Mode { dark: Box<Color>, light: Box<Color> },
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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawShape {
    rect: Option<RawRect>,
    circle: Option<RawCircle>,
    when: Option<Expr>,
}

#[derive(Deserialize)]
struct RawRect {
    x: Expr,
    y: Expr,
    w: Expr,
    h: Expr,
    r: Option<Expr>,
    fill: Option<Color>,
    stroke: Option<Color>,
    stroke_width: Option<Expr>,
}

#[derive(Deserialize)]
struct RawCircle {
    x: Expr,
    y: Expr,
    r: Expr,
    fill: Color,
}

/// A shape with its colors resolved; its numbers wait for the window's geometry.
pub struct Shape {
    when: Option<Expr>,
    kind: Kind,
}

enum Kind {
    Rect { x: Expr, y: Expr, w: Expr, h: Expr, r: Option<Expr>, fill: Option<Rgba>, stroke: Option<Rgba>, stroke_width: Option<Expr> },
    Circle { x: Expr, y: Expr, r: Expr, fill: Rgba },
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
            Color::Mode { dark, light } => self.resolve(if self.dark { dark } else { light }, depth)?,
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
        let shapes = |list: &[RawShape]| list.iter().map(|s| s.resolve(&cx)).collect::<Result<Vec<_>, _>>();
        Ok(Look { style, background, decorate: None, under: shapes(&self.under)?, over: shapes(&self.over)? })
    }
}

impl RawShape {
    fn resolve(&self, cx: &Ctx) -> Result<Shape, String> {
        let fill = |c: &Option<Color>| c.as_ref().map(|c| cx.color(c)).transpose();
        let kind = match (&self.rect, &self.circle) {
            (Some(r), None) => Kind::Rect {
                x: r.x.clone(),
                y: r.y.clone(),
                w: r.w.clone(),
                h: r.h.clone(),
                r: r.r.clone(),
                fill: fill(&r.fill)?,
                stroke: fill(&r.stroke)?,
                stroke_width: r.stroke_width.clone(),
            },
            (None, Some(c)) => Kind::Circle { x: c.x.clone(), y: c.y.clone(), r: c.r.clone(), fill: cx.color(&c.fill)? },
            _ => return Err("a shape has one of \"rect\" or \"circle\"".into()),
        };
        Ok(Shape { when: self.when.clone(), kind })
    }
}

/// The SVG of `shapes` in the window `g`, attributes in the order the frames wrote them.
pub fn draw(shapes: &[Shape], g: &Geom) -> String {
    let mut s = String::new();
    for sh in shapes.iter().filter(|sh| sh.when.as_ref().is_none_or(|e| e.eval(g) != 0.0)) {
        match &sh.kind {
            Kind::Rect { x, y, w, h, r, fill, stroke, stroke_width } => {
                let _ = write!(s, r#"<rect x="{}" y="{}" width="{}" height="{}""#, x.eval(g), y.eval(g), w.eval(g), h.eval(g));
                if let Some(r) = r {
                    let _ = write!(s, r#" rx="{}""#, r.eval(g));
                }
                match fill {
                    Some(c) => {
                        let _ = write!(s, " {}", c.fill());
                    }
                    None => s.push_str(r#" fill="none""#),
                }
                if let Some(c) = stroke {
                    let _ = write!(s, " {}", c.stroke());
                }
                if let Some(w) = stroke_width {
                    let _ = write!(s, r#" stroke-width="{}""#, w.eval(g));
                }
                s.push_str("/>");
            }
            Kind::Circle { x, y, r, fill } => {
                let _ = write!(s, r#"<circle cx="{}" cy="{}" r="{}" {}/>"#, x.eval(g), y.eval(g), r.eval(g), fill.fill());
            }
        }
    }
    s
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
                        draw(&look.under, &geom(bg));
                        draw(&look.over, &geom(bg));
                    }
                }
            }
        }
    }

    #[test]
    fn vercel_gridlines_follow_a_wide_window() {
        let look = builtin("vercel", &THEMES[1], true).unwrap();
        assert!(draw(&look.under, &geom(true)).contains(r#"width="1200" height="1""#));
        let wide = Geom { win_w: 2000.0, ..geom(true) };
        assert!(draw(&look.under, &wide).contains(r#"width="2300" height="1""#));
        assert_eq!(draw(&look.under, &geom(false)), "");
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
