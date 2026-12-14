//! How each theme's window looks. ray.so draws most themes in its DefaultFrame and gives each
//! partner theme a frame of its own (app/(navigation)/(code)/components/frames/*); each of
//! those is ported in a file here. Looks written as data (`looks/*.json`, see looks.rs) come first:
//! `rayso`, the brickkit.dev code window `brick`, and `vercel`.

use crate::color::Rgba;
use crate::theme::{Frame, Theme};
use base64::Engine;
use serde_json::Value;

mod auth0;
mod aws;
mod browserbase;
mod clerk;
mod cloudflare;
mod default;
mod e2b;
mod elevenlabs;
mod firecrawl;
mod gemini;
mod mintlify;
mod nuxt;
mod openai;
mod prisma;
mod resend;
mod stripe;
mod supabase;
mod tailwind;
mod triggerdev;

/// The window's measurements and colors.
pub struct Style {
    pub radius: f32,
    pub font_size: f32,
    pub line: f32,
    /// Height of the title bar (0 for none), and the y of its dots' centers.
    pub bar: f32,
    pub bar_cy: f32,
    /// A 1px rule under the bar.
    pub bar_rule: Option<Rgba>,
    /// Dot radius; 0 draws no dots.
    pub dot_r: f32,
    pub dot_x: f32,
    pub dot_step: f32,
    pub dot_color: Rgba,
    pub title_mono: bool,
    /// Title size and letter spacing in px; ray.so's default is 12px Inter at 0.32.
    pub title_size: f32,
    pub title_spacing: f32,
    /// False hides the title, for frames whose header has none.
    pub show_title: bool,
    pub title_color: Rgba,
    /// None centers the title; Some(x) starts it x from the window's left edge.
    pub title_x: Option<f32>,
    pub pad_top: f32,
    pub pad_x: f32,
    pub pad_bottom: f32,
    pub window: Rgba,
    /// (outset, stroke width, color); a negative outset draws inside the window.
    pub rings: Vec<(f32, f32, Rgba)>,
    /// (y offset, blur, spread, color), as CSS box-shadow.
    pub shadows: Vec<(f32, f32, f32, Rgba)>,
    pub highlight_bg: Rgba,
    pub highlight_bar: Rgba,
    /// Color of line numbers; the code's foreground at 35% when None.
    pub line_number: Option<Rgba>,
    /// The language's name at the right of the header, for frames whose header ends in a `.language`.
    pub label: Option<Label>,
    /// Opacity of the lines that are not highlighted, when any line is.
    pub dim_others: Option<f32>,
    /// ray.so drops box-shadows with the background off; some frames keep them.
    pub shadows_without_background: bool,
}

/// A header's language label: `font` is a built-in font id (Inter when None), `inset` its distance
/// from the window's right edge, and `cy` its vertical center below the window's top.
pub struct Label {
    pub font: Option<&'static str>,
    pub size: f32,
    pub inset: f32,
    pub cy: f32,
    pub color: Rgba,
}

pub enum Background {
    /// ray.so's linear-gradient(140deg, from, to).
    Gradient,
    /// The brickkit.dev hero dither, painted under the SVG.
    Dither,
    /// A flat color.
    Solid(Rgba),
    /// Nothing: the frame's `decorate` draws it.
    Custom,
}

/// The drawn title: its text, left edge, baseline, width and size, for underlines and the like.
pub struct Title<'a> {
    pub text: &'a str,
    pub x: f32,
    pub baseline: f32,
    pub w: f32,
    pub size: f32,
}

/// Where everything landed, for a frame's decorations.
pub struct Geom<'a> {
    pub title: Option<Title<'a>>,
    pub dark: bool,
    /// False with --no-bg: frames draw only what ray.so keeps without a background.
    pub background: bool,
    pub w: f32,
    pub h: f32,
    pub padding: f32,
    pub wx: f32,
    pub wy: f32,
    pub win_w: f32,
    pub win_h: f32,
}

/// SVG drawn between the background and the window, and over everything.
#[derive(Default)]
pub struct Decor {
    pub under: String,
    pub over: String,
}

pub struct Look {
    pub style: Style,
    pub background: Background,
    /// Code-drawn decorations, for the frames not yet written as data.
    pub decorate: Option<fn(&Geom) -> Decor>,
    /// Shapes of a look file, drawn under the window and over everything.
    pub under: Vec<crate::looks::Shape>,
    pub over: Vec<crate::looks::Shape>,
}

pub fn look(theme: &Theme, dark: bool) -> Result<Look, String> {
    let id = if theme.frame == Frame::Brick { "brick" } else { theme.id.as_str() };
    let has_data = crate::looks::has(id);
    if let Some(look) = &theme.look {
        let name = format!("{} (look)", theme.file.as_deref().unwrap_or(&theme.id));
        // A look without `extends` builds on the look its theme would have had.
        let mut look = look.clone();
        if let Some(o) = look.as_object_mut() {
            o.entry("extends").or_insert(Value::from(if has_data { id } else { "rayso" }));
        }
        return crate::looks::build(&name, look, theme, dark);
    }
    if has_data {
        return crate::looks::builtin(id, theme, dark);
    }
    Ok(match id {
        "auth0" => auth0::look(theme, dark),
        "aws" => aws::look(theme, dark),
        "browserbase" => browserbase::look(theme, dark),
        "clerk" => clerk::look(theme, dark),
        "cloudflare" => cloudflare::look(theme, dark),
        "e2b" => e2b::look(theme, dark),
        "elevenlabs" => elevenlabs::look(theme, dark),
        "firecrawl" => firecrawl::look(theme, dark),
        "gemini" => gemini::look(theme, dark),
        "mintlify" => mintlify::look(theme, dark),
        "nuxt" => nuxt::look(theme, dark),
        "openai" => openai::look(theme, dark),
        "prisma" => prisma::look(theme, dark),
        "resend" => resend::look(theme, dark),
        "stripe" => stripe::look(theme, dark),
        "supabase" => supabase::look(theme, dark),
        "tailwind" => tailwind::look(theme, dark),
        "triggerdev" => triggerdev::look(theme, dark),
        _ => default::look(theme, dark),
    })
}

/// ray.so's DefaultFrame (app/globals.css frame colors, DefaultFrame.module.css), which most frames build on.
pub fn rayso(theme: &Theme, dark: bool) -> Look {
    crate::looks::builtin("rayso", theme, dark).unwrap_or_else(|e| panic!("{e}"))
}

/// An `<image>` of a built-in asset, stretched or tiled by `extra` attributes.
pub fn image(data: &[u8], mime: &str, x: f32, y: f32, w: f32, h: f32, extra: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD.encode(data);
    format!(r#"<image x="{x}" y="{y}" width="{w}" height="{h}" href="data:{mime};base64,{b64}" {extra}/>"#)
}

pub fn hex(s: &str) -> Rgba {
    crate::color::parse(s).unwrap_or(Rgba::hex(255, 0, 255, 1.0))
}
