//! Brick's brand themes and ray.so's public themes, turned into syntect themes with ray.so's own
//! scope-to-color rules (data/rayso-scopes.json), so tokens get the colors ray.so gives them.

use crate::color::{self, Rgba};
use serde::Deserialize;
use serde_json::Value;
use std::path::Path;
use std::collections::HashMap;
use std::str::FromStr;
use std::sync::LazyLock;
use syntect::highlighting as hl;

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub id: String,
    pub name: String,
    pub background: Background,
    pub font: Option<String>,
    #[serde(default)]
    pub partner: bool,
    #[serde(default)]
    pub line_numbers: bool,
    pub syntax: Syntax,
    /// Mode when neither --dark nor --light is given. ray.so defaults to dark.
    pub prefers: Option<String>,
    /// Draw the Brick logo and brickkit.dev on the background.
    #[serde(default)]
    pub watermark: bool,
    /// "brick" draws the brickkit.dev code window on the hero's dither; ray.so's window otherwise.
    #[serde(default)]
    pub frame: Frame,
    /// A window look in the format of looks/*.json, from a user theme file.
    #[serde(default)]
    pub look: Option<serde_json::Value>,
    /// The user theme file this came from, for error messages.
    #[serde(skip)]
    pub file: Option<String>,
}

#[derive(Deserialize, Debug, Default, PartialEq, Clone, Copy)]
#[serde(rename_all = "lowercase")]
pub enum Frame {
    #[default]
    Rayso,
    Brick,
}

#[derive(Deserialize, Debug)]
pub struct Background {
    pub from: String,
    pub to: String,
}

#[derive(Deserialize, Debug)]
pub struct Syntax {
    pub light: Option<HashMap<String, String>>,
    pub dark: Option<HashMap<String, String>>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scopes {
    token_colors: Vec<TokenColor>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TokenColor {
    scope: Vec<String>,
    foreground: Option<String>,
    font_style: Option<String>,
}

pub static THEMES: LazyLock<Vec<Theme>> = LazyLock::new(|| {
    let mut all: Vec<Theme> = serde_json::from_str(include_str!("../data/brand-themes.json")).expect("brand-themes.json");
    all.extend(serde_json::from_str::<Vec<Theme>>(include_str!("../data/rayso-themes.json")).expect("rayso-themes.json"));
    all
});

static RAYSO_SCOPES: LazyLock<Scopes> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/rayso-scopes.json")).expect("rayso-scopes.json"));
static BRICK_SCOPES: LazyLock<Scopes> =
    LazyLock::new(|| serde_json::from_str(include_str!("../data/brick-scopes.json")).expect("brick-scopes.json"));

/// A built-in theme by id, or a user theme file when `spec` ends in .json (relative to `dir`).
/// A file may `extends` a built-in theme and override its fields, and may carry a `look`.
pub fn load(spec: &str, dir: &Path) -> Result<&'static Theme, String> {
    if !spec.ends_with(".json") {
        return find(spec).ok_or_else(|| format!("unknown theme \"{spec}\", run plaq --themes"));
    }
    let path = dir.join(spec);
    let shown = path.display();
    let text = std::fs::read_to_string(&path).map_err(|e| format!("cannot read {shown}: {e}"))?;
    let mut user: Value = serde_json::from_str(&text).map_err(|e| format!("{shown}: {e}"))?;
    let obj = user.as_object_mut().ok_or_else(|| format!("{shown}: a theme file is a JSON object"))?;
    let mut theme = match obj.remove("extends") {
        None => {
            let stem = path.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned());
            serde_json::json!({ "id": stem, "name": stem })
        }
        Some(Value::String(id)) => builtin_json(&id).ok_or_else(|| format!("{shown}: \"extends\" names no built-in theme \"{id}\""))?,
        Some(_) => return Err(format!("{shown}: \"extends\" must be a theme id")),
    };
    crate::looks::merge(&mut theme, user);
    let mut theme: Theme = serde_json::from_value(theme).map_err(|e| format!("{shown}: {e}"))?;
    if theme.syntax.dark.is_none() && theme.syntax.light.is_none() {
        return Err(format!("{shown}: \"syntax\" needs colors for \"dark\" or \"light\""));
    }
    for c in [&theme.background.from, &theme.background.to].into_iter().chain(theme.syntax.dark.iter().chain(&theme.syntax.light).flat_map(|m| m.values())) {
        color::parse(c).ok_or_else(|| format!("{shown}: bad color \"{c}\""))?;
    }
    theme.file = Some(shown.to_string());
    // The process renders and exits, so the theme lives as long as the built-ins.
    Ok(Box::leak(Box::new(theme)))
}

fn builtin_json(id: &str) -> Option<Value> {
    [include_str!("../data/brand-themes.json"), include_str!("../data/rayso-themes.json")]
        .into_iter()
        .flat_map(|src| serde_json::from_str::<Vec<Value>>(src).expect("built-in themes"))
        .find(|t| t["id"].as_str().is_some_and(|i| i.eq_ignore_ascii_case(id)))
}

pub fn find(id: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.id.eq_ignore_ascii_case(id))
}

impl Theme {
    pub fn modes(&self) -> &'static str {
        match (self.syntax.dark.is_some(), self.syntax.light.is_some()) {
            (true, true) => "dark/light",
            (true, false) => "dark",
            _ => "light",
        }
    }

    /// Resolves the mode: a theme with one mode always uses it, as on ray.so.
    pub fn is_dark(&self, asked: Option<bool>) -> bool {
        match (self.syntax.dark.is_some(), self.syntax.light.is_some()) {
            (true, true) => asked.unwrap_or(self.prefers.as_deref() != Some("light")),
            (dark, _) => dark,
        }
    }

    pub fn vars(&self, dark: bool) -> &HashMap<String, String> {
        let (want, other) = if dark { (&self.syntax.dark, &self.syntax.light) } else { (&self.syntax.light, &self.syntax.dark) };
        want.as_ref().or(other.as_ref()).expect("a theme has at least one mode")
    }

    pub fn color(&self, dark: bool, var: &str) -> Option<Rgba> {
        self.vars(dark).get(var).and_then(|c| color::parse(c))
    }

    pub fn foreground(&self, dark: bool) -> Rgba {
        self.color(dark, "--ray-foreground").unwrap_or(if dark { Rgba::hex(255, 255, 255, 1.0) } else { Rgba::hex(0, 0, 0, 1.0) })
    }

    pub fn syntect(&self, dark: bool) -> hl::Theme {
        let rgba = |c: Rgba| hl::Color { r: c.r, g: c.g, b: c.b, a: (c.a * 255.0).round() as u8 };
        let rules = if self.frame == Frame::Brick { &BRICK_SCOPES } else { &RAYSO_SCOPES };
        let scopes = rules
            .token_colors
            .iter()
            .filter(|t| !t.scope.is_empty())
            .filter_map(|t| {
                let fg = t.foreground.as_deref().and_then(|v| self.color(dark, v)).map(rgba);
                let bold = t.font_style.as_deref().is_some_and(|s| s.contains("bold"));
                if fg.is_none() && !bold {
                    return None;
                }
                Some(hl::ThemeItem {
                    scope: hl::ScopeSelectors::from_str(&t.scope.join(", ")).ok()?,
                    style: hl::StyleModifier { foreground: fg, background: None, font_style: bold.then_some(hl::FontStyle::BOLD) },
                })
            })
            .collect();
        hl::Theme {
            settings: hl::ThemeSettings { foreground: Some(rgba(self.foreground(dark))), ..Default::default() },
            scopes,
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_theme_color_parses() {
        for t in THEMES.iter() {
            for c in [&t.background.from, &t.background.to] {
                assert!(color::parse(c).is_some(), "{}: {c}", t.id);
            }
            for vars in [&t.syntax.dark, &t.syntax.light].into_iter().flatten() {
                for (k, v) in vars {
                    assert!(color::parse(v).is_some(), "{} {k}: {v}", t.id);
                }
            }
        }
    }

    fn write(name: &str, json: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join("plaq-test-themes");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(name), json).unwrap();
        dir
    }

    #[test]
    fn a_user_theme_extends_a_built_in_and_overrides_fields() {
        let dir = write("t-extends.json", r##"{ "extends": "candy", "background": { "to": "#123456" }, "syntax": { "dark": { "--ray-foreground": "#abcdef" } } }"##);
        let t = load("t-extends.json", &dir).unwrap();
        assert_eq!((t.id.as_str(), t.background.to.as_str()), ("candy", "#123456"));
        assert_eq!(t.background.from, find("candy").unwrap().background.from, "untouched fields stay");
        assert_eq!(t.foreground(true), color::parse("#abcdef").unwrap());
        assert!(t.syntax.dark.as_ref().unwrap().len() > 1, "syntax colors merge key by key");
    }

    #[test]
    fn a_user_theme_file_names_its_mistakes() {
        let dir = write("t-bad.json", r#"{ "extends": "nope" }"#);
        assert!(load("t-bad.json", &dir).unwrap_err().contains("t-bad.json"));
        let dir = write("t-color.json", r#"{ "extends": "candy", "background": { "from": "blue-ish" } }"#);
        assert!(load("t-color.json", &dir).unwrap_err().contains("blue-ish"));
        assert!(load("missing.json", &dir).unwrap_err().contains("missing.json"));
        let dir = write("t-nomode.json", r##"{ "background": { "from": "#000", "to": "#111" }, "syntax": {} }"##);
        assert!(load("t-nomode.json", &dir).unwrap_err().contains("t-nomode.json"), "no panic for a theme without a mode");
        let dir = write("t-nulled.json", r#"{ "extends": "stripe", "syntax": { "dark": null } }"#);
        assert!(load("t-nulled.json", &dir).unwrap_err().contains("t-nulled.json"));
    }

    #[test]
    fn brand_themes_come_first_and_ids_are_unique() {
        assert_eq!(THEMES[0].id, "brick");
        let mut ids: Vec<_> = THEMES.iter().map(|t| t.id.as_str()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), THEMES.len());
    }
}
