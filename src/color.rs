//! Parses the CSS colors ray.so's themes use: hex, rgb(a), hsl(a) and oklch.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: f32,
}

impl Rgba {
    pub const fn hex(r: u8, g: u8, b: u8, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// `fill="#rrggbb" fill-opacity=".."`, the form resvg reads for any of the inputs.
    pub fn fill(&self) -> String {
        let hex = format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b);
        if self.a >= 1.0 { format!(r#"fill="{hex}""#) } else { format!(r#"fill="{hex}" fill-opacity="{:.3}""#, self.a) }
    }

    pub fn stop(&self) -> String {
        format!(r##"stop-color="#{:02x}{:02x}{:02x}" stop-opacity="{:.3}""##, self.r, self.g, self.b, self.a)
    }

    pub fn stroke(&self) -> String {
        format!(r##"stroke="#{:02x}{:02x}{:02x}" stroke-opacity="{:.3}""##, self.r, self.g, self.b, self.a)
    }
}

pub fn parse(input: &str) -> Option<Rgba> {
    let s = input.trim().to_ascii_lowercase();
    if let Some(hex) = s.strip_prefix('#') {
        return parse_hex(hex);
    }
    let (name, rest) = s.split_once('(')?;
    let args: Vec<&str> = rest.strip_suffix(')')?.split([',', '/', ' ']).filter(|a| !a.is_empty()).collect();
    let alpha = |i: usize| args.get(i).map_or(Some(1.0), |a| number(a, 1.0));
    match name {
        "rgb" | "rgba" => Some(Rgba {
            r: channel(number(args.first()?, 255.0)?),
            g: channel(number(args.get(1)?, 255.0)?),
            b: channel(number(args.get(2)?, 255.0)?),
            a: alpha(3)?,
        }),
        "hsl" | "hsla" => {
            let h = args.first()?.trim_end_matches("deg").parse::<f32>().ok()?;
            let (r, g, b) = hsl(h, number(args.get(1)?, 1.0)?, number(args.get(2)?, 1.0)?);
            Some(Rgba { r: unit(r), g: unit(g), b: unit(b), a: alpha(3)? })
        }
        "oklch" => {
            let l = number(args.first()?, 1.0)?;
            let c = args.get(1)?.parse::<f32>().ok()?;
            let h = args.get(2)?.trim_end_matches("deg").parse::<f32>().ok()?;
            let (r, g, b) = oklch(l, c, h);
            Some(Rgba { r: unit(r), g: unit(g), b: unit(b), a: alpha(3)? })
        }
        _ => None,
    }
}

fn parse_hex(h: &str) -> Option<Rgba> {
    let digit = |i: usize, n: usize| u8::from_str_radix(h.get(i..i + n)?, 16).ok().map(|v| if n == 1 { v * 17 } else { v });
    match h.len() {
        3 | 4 => Some(Rgba { r: digit(0, 1)?, g: digit(1, 1)?, b: digit(2, 1)?, a: if h.len() == 4 { digit(3, 1)? as f32 / 255.0 } else { 1.0 } }),
        6 | 8 => Some(Rgba { r: digit(0, 2)?, g: digit(2, 2)?, b: digit(4, 2)?, a: if h.len() == 8 { digit(6, 2)? as f32 / 255.0 } else { 1.0 } }),
        _ => None,
    }
}

/// A number, or a percentage of `full`.
fn number(s: &str, full: f32) -> Option<f32> {
    match s.strip_suffix('%') {
        Some(p) => p.parse::<f32>().ok().map(|p| p / 100.0 * full),
        None => s.parse().ok(),
    }
}

fn channel(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn unit(v: f32) -> u8 {
    channel(v * 255.0)
}

fn hsl(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = h.rem_euclid(360.0) / 60.0;
    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());
    let (r, g, b) = match hp as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    (r + m, g + m, b + m)
}

fn oklch(l: f32, c: f32, h: f32) -> (f32, f32, f32) {
    let (a, b) = (c * h.to_radians().cos(), c * h.to_radians().sin());
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    let gamma = |x: f32| if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
    (
        gamma(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        gamma(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_),
        gamma(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_form_the_themes_use() {
        assert_eq!(parse("#fff"), Some(Rgba::hex(255, 255, 255, 1.0)));
        assert_eq!(parse(" #e9950c"), Some(Rgba::hex(0xe9, 0x95, 0x0c, 1.0)));
        assert_eq!(parse("#00000080").map(|c| (c.r, (c.a * 100.0).round())), Some((0, 50.0)));
        assert_eq!(parse("rgba(0, 0, 0, 0.75)"), Some(Rgba::hex(0, 0, 0, 0.75)));
        assert_eq!(parse("hsla(0, 0%, 9%,1)"), Some(Rgba::hex(23, 23, 23, 1.0)));
        assert_eq!(parse("hsl(0 100% 50% / 0.5)"), Some(Rgba::hex(255, 0, 0, 0.5)));
        // oklch(62.8% 0.2577 29.23) is sRGB red.
        let red = parse("oklch(62.8% 0.2577 29.23)").unwrap();
        assert!(red.r >= 254 && red.g <= 2 && red.b <= 2, "{red:?}");
        assert_eq!(parse("nonsense"), None);
    }
}
