//! The numbers in a look file: a number, or a string such as "max(1200, win_w + 300)".
//! Also templates: text with `{expression}` holes, for path data and transforms.
//! Evaluated in f32, as the layout is, so a look draws the same pixels as the Rust it replaced.

use crate::frames::Geom;
use serde::{Deserialize, Deserializer, de::Error};

/// What an expression may read. title_* are 0 when the window has no title.
pub const VARS: [&str; 13] = [
    "w", "h", "padding", "wx", "wy", "win_w", "win_h", "dark", "background", "title_x", "title_baseline", "title_w",
    "title_size",
];

#[derive(Debug, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Lt,
    Ge,
    Le,
    Eq,
    And,
    Or,
}

#[derive(Debug, Clone)]
pub enum Expr {
    Num(f32),
    Var(&'static str),
    Neg(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
}

#[derive(Debug, Clone, Copy)]
pub enum Func {
    Max,
    Min,
    Sqrt,
}

impl<'de> Deserialize<'de> for Expr {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            N(f32),
            S(String),
        }
        match Raw::deserialize(d)? {
            Raw::N(n) => Ok(Expr::Num(n)),
            Raw::S(s) => parse(&s).map_err(|e| D::Error::custom(format!("expression \"{s}\": {e}"))),
        }
    }
}

impl Expr {
    pub fn eval(&self, g: &Geom) -> f32 {
        let flag = |b: bool| if b { 1.0 } else { 0.0 };
        match self {
            Expr::Num(n) => *n,
            Expr::Var(v) => {
                let t = g.title.as_ref();
                match *v {
                    "w" => g.w,
                    "h" => g.h,
                    "padding" => g.padding,
                    "wx" => g.wx,
                    "wy" => g.wy,
                    "win_w" => g.win_w,
                    "win_h" => g.win_h,
                    "dark" => flag(g.dark),
                    "background" => flag(g.background),
                    "title_x" => t.map_or(0.0, |t| t.x),
                    "title_baseline" => t.map_or(0.0, |t| t.baseline),
                    "title_w" => t.map_or(0.0, |t| t.w),
                    "title_size" => t.map_or(0.0, |t| t.size),
                    _ => 0.0,
                }
            }
            Expr::Neg(e) => -e.eval(g),
            Expr::Bin(op, a, b) => {
                let (a, b) = (a.eval(g), b.eval(g));
                match op {
                    Op::Add => a + b,
                    Op::Sub => a - b,
                    Op::Mul => a * b,
                    Op::Div => a / b,
                    Op::Gt => flag(a > b),
                    Op::Lt => flag(a < b),
                    Op::Ge => flag(a >= b),
                    Op::Le => flag(a <= b),
                    Op::Eq => flag(a == b),
                    Op::And => flag(a != 0.0 && b != 0.0),
                    Op::Or => flag(a != 0.0 || b != 0.0),
                }
            }
            Expr::Call(f, args) => {
                let mut vals = args.iter().map(|a| a.eval(g));
                match f {
                    Func::Max => vals.reduce(f32::max),
                    Func::Min => vals.reduce(f32::min),
                    Func::Sqrt => vals.next().map(f32::sqrt),
                }
                .unwrap_or(0.0)
            }
        }
    }
}

/// Text with `{expression}` holes, such as "M{wx} {wy + 40}V0".
#[derive(Debug, Clone)]
pub struct Template(Vec<(String, Option<Expr>)>);

impl<'de> Deserialize<'de> for Template {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let src = String::deserialize(d)?;
        let mut parts = Vec::new();
        let mut rest = src.as_str();
        while let Some((lit, after)) = rest.split_once('{') {
            let (ex, tail) = after.split_once('}').ok_or_else(|| D::Error::custom(format!("template \"{src}\": missing \"}}\"")))?;
            let e = parse(ex).map_err(|e| D::Error::custom(format!("template \"{src}\": expression \"{ex}\": {e}")))?;
            parts.push((lit.to_string(), Some(e)));
            rest = tail;
        }
        parts.push((rest.to_string(), None));
        Ok(Template(parts))
    }
}

impl Template {
    pub fn eval(&self, g: &Geom) -> String {
        self.0.iter().fold(String::new(), |s, (lit, e)| format!("{s}{}{}", xml_attr(lit), e.as_ref().map_or(String::new(), |e| e.eval(g).to_string())))
    }
}

/// Template text goes into an SVG attribute: a theme file cannot close the quote or open a tag.
fn xml_attr(s: &str) -> String {
    s.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

pub fn parse(src: &str) -> Result<Expr, String> {
    let mut p = Parser { s: src.as_bytes(), i: 0 };
    let e = p.or()?;
    p.ws();
    match p.s.get(p.i) {
        None => Ok(e),
        Some(_) => Err(format!("unexpected \"{}\" at {}", &src[p.i..], p.i)),
    }
}

struct Parser<'a> {
    s: &'a [u8],
    i: usize,
}

impl Parser<'_> {
    fn ws(&mut self) {
        while self.s.get(self.i).is_some_and(u8::is_ascii_whitespace) {
            self.i += 1;
        }
    }

    fn eat(&mut self, t: &str) -> bool {
        self.ws();
        let hit = self.s[self.i..].starts_with(t.as_bytes());
        if hit {
            self.i += t.len();
        }
        hit
    }

    /// One left-associative precedence level: `next (op next)*`. Longer operators come first in `ops`.
    fn level(&mut self, ops: &[(&str, Op)], next: fn(&mut Self) -> Result<Expr, String>) -> Result<Expr, String> {
        let mut left = next(self)?;
        'more: loop {
            for &(t, op) in ops {
                if self.eat(t) {
                    left = Expr::Bin(op, Box::new(left), Box::new(next(self)?));
                    continue 'more;
                }
            }
            return Ok(left);
        }
    }

    fn or(&mut self) -> Result<Expr, String> {
        self.level(&[("||", Op::Or)], Self::and)
    }
    fn and(&mut self) -> Result<Expr, String> {
        self.level(&[("&&", Op::And)], Self::cmp)
    }
    fn cmp(&mut self) -> Result<Expr, String> {
        self.level(&[(">=", Op::Ge), ("<=", Op::Le), ("==", Op::Eq), (">", Op::Gt), ("<", Op::Lt)], Self::add)
    }
    fn add(&mut self) -> Result<Expr, String> {
        self.level(&[("+", Op::Add), ("-", Op::Sub)], Self::mul)
    }
    fn mul(&mut self) -> Result<Expr, String> {
        self.level(&[("*", Op::Mul), ("/", Op::Div)], Self::unary)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat("-") { Ok(Expr::Neg(Box::new(self.unary()?))) } else { self.atom() }
    }

    fn atom(&mut self) -> Result<Expr, String> {
        self.ws();
        let start = self.i;
        let take = |p: &mut Self, ok: fn(&u8) -> bool| {
            while p.s.get(p.i).is_some_and(ok) {
                p.i += 1;
            }
        };
        match self.s.get(start) {
            Some(b'(') => {
                self.i += 1;
                let e = self.or()?;
                if self.eat(")") { Ok(e) } else { Err(format!("missing \")\" at {}", self.i)) }
            }
            Some(c) if c.is_ascii_digit() || *c == b'.' => {
                take(self, |c| c.is_ascii_digit() || *c == b'.');
                let text = std::str::from_utf8(&self.s[start..self.i]).unwrap_or_default();
                text.parse().map(Expr::Num).map_err(|_| format!("bad number \"{text}\""))
            }
            Some(c) if c.is_ascii_alphabetic() || *c == b'_' => {
                take(self, |c| c.is_ascii_alphanumeric() || *c == b'_');
                let name = std::str::from_utf8(&self.s[start..self.i]).unwrap_or_default();
                if self.eat("(") {
                    let f = match name {
                        "max" => Func::Max,
                        "min" => Func::Min,
                        "sqrt" => Func::Sqrt,
                        _ => return Err(format!("unknown function \"{name}\"")),
                    };
                    let mut args = vec![self.or()?];
                    while self.eat(",") {
                        args.push(self.or()?);
                    }
                    if matches!(f, Func::Sqrt) && args.len() != 1 {
                        return Err("sqrt takes one argument".into());
                    }
                    return if self.eat(")") { Ok(Expr::Call(f, args)) } else { Err(format!("missing \")\" at {}", self.i)) };
                }
                VARS.iter().find(|v| **v == name).map(|v| Expr::Var(v)).ok_or_else(|| format!("unknown variable \"{name}\""))
            }
            Some(_) => Err(format!("unexpected \"{}\" at {start}", String::from_utf8_lossy(&self.s[start..]))),
            None => Err("expression ends early".into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frames::{Geom, Title};

    fn geom() -> Geom<'static> {
        let title = Some(Title { text: "a.ts", x: 10.0, baseline: 20.0, w: 30.0, size: 12.0 });
        Geom { title, dark: true, background: false, w: 500.0, h: 300.0, padding: 64.0, wx: 64.0, wy: 64.0, win_w: 372.0, win_h: 172.0 }
    }

    fn ev(src: &str) -> f32 {
        parse(src).unwrap().eval(&geom())
    }

    #[test]
    fn precedence_and_associativity() {
        assert_eq!(ev("1 + 2 * 3"), 7.0);
        assert_eq!(ev("(1 + 2) * 3"), 9.0);
        assert_eq!(ev("10 - 4 - 3"), 3.0);
        assert_eq!(ev("8 / 4 / 2"), 1.0);
        assert_eq!(ev("-2 * -3"), 6.0);
        assert_eq!(ev("1 + 1 > 1 && 2 < 3"), 1.0);
        assert_eq!(ev("0 || 0 && 1"), 0.0);
        assert_eq!(ev("3 >= 3"), 1.0);
        assert_eq!(ev("3 <= 2"), 0.0);
        assert_eq!(ev("2 == 2"), 1.0);
    }

    #[test]
    fn functions_and_variables() {
        assert_eq!(ev("max(1200, win_w + 300)"), 1200.0);
        assert_eq!(ev("max(1, 5, 3)"), 5.0);
        assert_eq!(ev("sqrt(2 * 8)"), 4.0);
        assert_eq!(ev("min(4, 2 + 1)"), 3.0);
        assert_eq!(ev("wx + win_w - 1"), 435.0);
        assert_eq!(ev("dark + background"), 1.0);
        assert_eq!(ev("title_x + title_w"), 40.0);
    }

    #[test]
    fn templates_fill_their_holes() {
        let t: Template = serde_json::from_str(r#""M{wx} {wy + 0.5}V0Z""#).unwrap();
        assert_eq!(t.eval(&geom()), "M64 64.5V0Z");
        assert!(serde_json::from_str::<Template>(r#""M{nope}""#).is_err());
        assert!(serde_json::from_str::<Template>(r#""M{wx""#).is_err());
    }

    #[test]
    fn template_text_cannot_leave_its_attribute() {
        let t: Template = serde_json::from_str(r#""M0 0\"/><rect x=\"{wx}""#).unwrap();
        assert_eq!(t.eval(&geom()), "M0 0&quot;/&gt;&lt;rect x=&quot;64");
    }

    #[test]
    fn bad_input_is_an_error() {
        for bad in ["", "1 +", "foo", "max(", "sqrt(2, 3)", "cos(1)", "(1", "1 2", "2 = 2", "win_x * 2"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
        assert!(parse("win_x").unwrap_err().contains("win_x"));
    }
}
