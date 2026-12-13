//! Plenty Calculator's maths (0.20.4's `Calc.kt`, in Rust): the sum being typed, as the keys pressed ("7", "×",
//! "sin(", "π"...), so Delete takes back one key at a time; working it out; showing numbers; pasting.
//!
//! What it understands: + − × ÷, brackets (unclosed ones close themselves), % (on its own, a hundredth; after + or −,
//! that percentage of what came before, so 200 + 10% is 220), powers (^, ², ⁻¹), !, √, sin cos tan and their
//! inverses (in degrees or radians), ln, log, eˣ, 10ˣ, |x|, π, e, Ans (the last answer) and E (times ten to the).
//! Two things side by side multiply: 2π, 3(4), (1+2)(3+4).
//!
//! ```
//! use calc::{evaluate, show::format};
//! let keys: Vec<String> = ["2", "0", "0", "+", "1", "0", "%"].iter().map(|k| k.to_string()).collect();
//! assert_eq!(format(&evaluate(&keys, true, calc::Num::ZERO, || 0.5).unwrap(), None, true), "220");
//! ```

pub mod data;
pub mod modes;
pub mod new_tools;
pub mod num;
pub mod pad;
pub mod paste;
pub mod region;
pub mod show;
pub mod tools;
pub mod units;
pub mod widget;

pub use num::{Num, Why};

/// Plus.
pub const ADD: &str = "+";
/// Minus (a true minus sign).
pub const SUB: &str = "−";
/// Times.
pub const MUL: &str = "×";
/// Divide.
pub const DIV: &str = "÷";
/// To the power.
pub const POW: &str = "^";
/// Percent.
pub const PCT: &str = "%";
/// Factorial.
pub const FACT: &str = "!";
/// Squared.
pub const SQUARE: &str = "²";
/// One over.
pub const INVERSE: &str = "⁻¹";
/// Open bracket.
pub const OPEN: &str = "(";
/// Close bracket.
pub const CLOSE: &str = ")";
/// π.
pub const PI_KEY: &str = "π";
/// e.
pub const E_KEY: &str = "e";
/// The last answer.
pub const ANS: &str = "Ans";
/// Times ten to the.
pub const EXP: &str = "E";
/// A random number from 0 to 1.
pub const RAND: &str = "Rand";

/// Functions, as their key reads; each opens a bracket.
pub const FUNCTIONS: [&str; 11] = [
    "sin(",
    "cos(",
    "tan(",
    "sin⁻¹(",
    "cos⁻¹(",
    "tan⁻¹(",
    "ln(",
    "log(",
    "√(",
    "abs(",
    "exp(",
];

/// The operators.
pub const OPERATORS: [&str; 5] = [ADD, SUB, MUL, DIV, POW];

/// The most keys a sum can have (typed or pasted).
pub const MAX_KEYS: usize = 300;

fn is_op(k: &str) -> bool {
    OPERATORS.contains(&k)
}

fn is_digit_key(k: &str) -> bool {
    k.len() == 1 && (k.as_bytes().first().is_some_and(u8::is_ascii_digit) || k == ".")
}

/// Is the sum complete enough to show its answer as you type (no operator hanging off the end)?
pub fn looks_finished(keys: &[String]) -> bool {
    let Some(last) = keys.last() else {
        return false;
    };
    !is_op(last)
        && last != EXP
        && !last.ends_with('(')
        && keys.iter().any(|k| {
            is_op(k)
                || k.ends_with('(')
                || [PCT, FACT, SQUARE, INVERSE, PI_KEY, E_KEY, ANS, RAND].contains(&k.as_str())
        })
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(Num),
    Sym(String),
    Fn(String),
}

fn sym(t: Option<&Tok>, s: &str) -> bool {
    matches!(t, Some(Tok::Sym(x)) if x == s)
}

fn tokenize(keys: &[String], ans: Num, random: &mut dyn FnMut() -> f64) -> Result<Vec<Tok>, Why> {
    let mut out = Vec::new();
    let mut num = String::new();
    let flush = |num: &mut String, out: &mut Vec<Tok>| -> Result<(), Why> {
        if num.is_empty() {
            return Ok(());
        }
        let s = std::mem::take(num);
        let mut v = s.strip_suffix('.').unwrap_or(&s).to_string();
        if v.is_empty() {
            v = "0".into();
        }
        if v.starts_with('.') {
            v = format!("0{v}");
        }
        out.push(Tok::Num(num::parse(&v).ok_or(Why::Incomplete)?));
        Ok(())
    };
    let mut i = 0;
    while let Some(k) = keys.get(i) {
        if is_digit_key(k) {
            num.push_str(k);
        } else if k == EXP && !num.is_empty() && !num.contains('E') {
            num.push('E');
            if keys.get(i + 1).map(String::as_str) == Some(SUB) {
                num.push('-');
                i += 1;
            }
            if !keys.get(i + 1).is_some_and(|n| {
                n.len() == 1 && n.as_bytes().first().is_some_and(u8::is_ascii_digit)
            }) {
                return Err(Why::Incomplete);
            }
        } else {
            flush(&mut num, &mut out)?;
            match k.as_str() {
                PI_KEY => out.push(Tok::Num(Num::Float(std::f64::consts::PI))),
                E_KEY => out.push(Tok::Num(Num::Float(std::f64::consts::E))),
                ANS => out.push(Tok::Num(ans)),
                RAND => out.push(Tok::Num(Num::from_f64(random()))),
                f if f.ends_with('(') && f.len() > 1 => {
                    out.push(Tok::Fn(f.trim_end_matches('(').to_string()))
                }
                s => out.push(Tok::Sym(s.to_string())),
            }
        }
        i += 1;
    }
    flush(&mut num, &mut out)?;
    // two things side by side multiply: 2π, 3(4), )(, 2sin(30)
    let mut joined: Vec<Tok> = Vec::with_capacity(out.len());
    for t in out {
        let prev = joined.last();
        let prev_ends = matches!(prev, Some(Tok::Num(_)))
            || [CLOSE, PCT, FACT, SQUARE, INVERSE]
                .iter()
                .any(|s| sym(prev, s));
        let starts = matches!(t, Tok::Num(_) | Tok::Fn(_)) || sym(Some(&t), OPEN);
        if prev_ends && starts {
            joined.push(Tok::Sym(MUL.into()));
        }
        joined.push(t);
    }
    Ok(joined)
}

/// Works out `keys`. `degrees`: angles in degrees. `ans`: the last answer. `random`: Rand's number.
pub fn evaluate(
    keys: &[String],
    degrees: bool,
    ans: Num,
    mut random: impl FnMut() -> f64,
) -> Result<Num, Why> {
    let tokens = tokenize(keys, ans, &mut random)?;
    if tokens.is_empty() {
        return Err(Why::Incomplete);
    }
    let mut p = Parser {
        t: &tokens,
        pos: 0,
        degrees,
        depth: 0,
    };
    let v = p.expression()?;
    // a stray ")": everything after it is ignored only if it's all closing brackets
    if tokens
        .get(p.pos..)
        .is_some_and(|rest| rest.iter().any(|t| !sym(Some(t), CLOSE)))
    {
        return Err(Why::Incomplete);
    }
    v.tidy()
}

struct Parser<'a> {
    t: &'a [Tok],
    pos: usize,
    degrees: bool,
    depth: usize,
}

/// Brackets and functions inside each other, at most (300 keys can't need more; it keeps the stack small).
const MAX_DEPTH: usize = 400;

impl Parser<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.pos)
    }

    fn is(&self, s: &str) -> bool {
        sym(self.peek(), s)
    }

    fn deeper(&mut self) -> Result<(), Why> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Why::TooBig);
        }
        Ok(())
    }

    fn expression(&mut self) -> Result<Num, Why> {
        self.deeper()?;
        let mut left = self.term()?;
        while self.is(ADD) || self.is(SUB) {
            let plus = self.is(ADD);
            self.pos += 1;
            let start = self.pos;
            let mut right = self.term()?;
            // 200 + 10% is 220: a percentage after + or − is of what came before
            let ended_pct = self.pos > start + 1 && sym(self.t.get(self.pos - 1), PCT);
            let only_pct = self
                .t
                .get(start..self.pos)
                .is_some_and(|r| !r.iter().any(|t| sym(Some(t), MUL) || sym(Some(t), DIV)));
            if ended_pct && only_pct {
                right = left.times(right);
            }
            left = left.plus(if plus { right } else { right.negate() });
        }
        self.depth -= 1;
        Ok(left)
    }

    fn term(&mut self) -> Result<Num, Why> {
        let mut left = self.unary()?;
        while self.is(MUL) || self.is(DIV) {
            let times = self.is(MUL);
            self.pos += 1;
            let right = self.unary()?;
            left = if times {
                left.times(right)
            } else {
                left.over(right)?
            };
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Num, Why> {
        self.deeper()?;
        let v = if self.is(SUB) {
            self.pos += 1;
            self.unary()?.negate()
        } else if self.is(ADD) {
            self.pos += 1;
            self.unary()?
        } else {
            self.power()?
        };
        self.depth -= 1;
        Ok(v)
    }

    fn power(&mut self) -> Result<Num, Why> {
        let base = self.postfix()?;
        if self.is(POW) {
            self.pos += 1;
            if self.peek().is_none() {
                return Err(Why::Incomplete);
            }
            let e = self.unary()?;
            return base.pow(e);
        }
        Ok(base)
    }

    fn postfix(&mut self) -> Result<Num, Why> {
        let mut v = self.primary()?;
        loop {
            v = if self.is(FACT) {
                self.pos += 1;
                factorial(v)?
            } else if self.is(PCT) {
                self.pos += 1;
                v.over(Num::int(100))?
            } else if self.is(SQUARE) {
                self.pos += 1;
                v.times(v)
            } else if self.is(INVERSE) {
                self.pos += 1;
                Num::int(1).over(v)?
            } else {
                return Ok(v);
            };
        }
    }

    fn primary(&mut self) -> Result<Num, Why> {
        let tok = self.peek().cloned().ok_or(Why::Incomplete)?;
        self.pos += 1;
        match tok {
            Tok::Num(n) => Ok(n),
            Tok::Fn(name) => {
                if self.peek().is_none() {
                    return Err(Why::Incomplete);
                }
                let inner = self.expression()?;
                if self.is(CLOSE) {
                    self.pos += 1;
                }
                self.apply(&name, inner)
            }
            Tok::Sym(s) if s == OPEN => {
                let v = self.expression()?;
                if self.is(CLOSE) {
                    self.pos += 1;
                }
                Ok(v)
            }
            Tok::Sym(_) => Err(Why::Incomplete),
        }
    }

    fn angle_to_rad(&self, v: f64) -> f64 {
        if self.degrees {
            v * std::f64::consts::PI / 180.0
        } else {
            v
        }
    }

    fn rad_to_angle(&self, v: f64) -> f64 {
        if self.degrees {
            v * 180.0 / std::f64::consts::PI
        } else {
            v
        }
    }

    fn apply(&self, name: &str, n: Num) -> Result<Num, Why> {
        let v = n.f64();
        // sin 180° is 0, not 1.2e-16
        let exact_trig = |r: f64| if r.abs() < 1e-12 { 0.0 } else { r };
        let r = match name {
            "sin" => exact_trig(self.angle_to_rad(v).sin()),
            "cos" => exact_trig(self.angle_to_rad(v).cos()),
            "tan" => {
                // tan 90° has no answer
                if self.degrees && ((v - 90.0) % 180.0).abs() < 1e-12 {
                    return Err(Why::NotANumber);
                }
                exact_trig(self.angle_to_rad(v).tan())
            }
            "sin⁻¹" | "cos⁻¹" => {
                if v.abs() > 1.0 {
                    return Err(Why::NotANumber);
                }
                self.rad_to_angle(if name == "sin⁻¹" {
                    v.asin()
                } else {
                    v.acos()
                })
            }
            "tan⁻¹" => self.rad_to_angle(v.atan()),
            "ln" | "log" => {
                if v.is_nan() || v <= 0.0 {
                    return Err(Why::NotANumber);
                }
                if name == "ln" {
                    v.ln()
                } else {
                    v.log10()
                }
            }
            "√" => {
                if n.is_negative() {
                    return Err(Why::NotANumber);
                }
                v.sqrt()
            }
            "abs" => {
                return Ok(if n.is_negative() { n.negate() } else { n });
            }
            "exp" => v.exp(),
            _ => return Err(Why::Incomplete),
        };
        Ok(Num::Float(r))
    }
}

fn factorial(v: Num) -> Result<Num, Why> {
    if v.is_negative() || !v.is_whole() {
        return Err(Why::NotANumber);
    }
    let n = v.f64();
    if n > 170.0 {
        return Err(Why::TooBig);
    }
    let mut r = Num::int(1);
    let mut i = 2i64;
    while (i as f64) <= n {
        r = r.times(Num::int(i));
        i += 1;
    }
    Ok(r)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::float_cmp
)]
mod tests;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::float_cmp
)]
mod tests_tools;
