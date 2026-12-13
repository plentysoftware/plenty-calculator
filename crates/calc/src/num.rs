//! The calculator's numbers: exact decimals where they reach, floating point tidied to 15 digits where they don't
//! (docs/REWRITE.md, "Numbers").

use rust_decimal::prelude::{FromPrimitive, ToPrimitive};
use rust_decimal::{Decimal, MathematicalOps, RoundingStrategy};

/// Significant digits an answer keeps (as 0.20.4: a double holds 15 exactly).
pub const DIGITS: u32 = 15;

/// A number: exact (`0.1 + 0.2` is exactly `0.3`) or, past what a decimal holds or after sin, ln and roots, a
/// floating-point number (which may be infinite or not a number until the answer is checked).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Num {
    /// An exact decimal.
    Exact(Decimal),
    /// Floating point.
    Float(f64),
}

/// Why a sum has no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    /// "Can't divide by 0"
    DivideByZero,
    /// "That has no answer"
    NotANumber,
    /// "Too big to show"
    TooBig,
    /// "Finish the sum first"
    Incomplete,
}

impl Num {
    /// Zero.
    pub const ZERO: Num = Num::Exact(Decimal::ZERO);

    /// From a whole number.
    pub fn int(n: i64) -> Num {
        Num::Exact(Decimal::from(n))
    }

    /// As floating point.
    pub fn f64(self) -> f64 {
        match self {
            Num::Exact(d) => d.to_f64().unwrap_or(0.0),
            Num::Float(f) => f,
        }
    }

    /// From floating point, kept exact when it reads the same as a decimal (its shortest form).
    pub fn from_f64(v: f64) -> Num {
        exact_from_f64(v).map_or(Num::Float(v), Num::Exact)
    }

    /// Is it zero?
    pub fn is_zero(self) -> bool {
        match self {
            Num::Exact(d) => d.is_zero(),
            Num::Float(f) => f == 0.0,
        }
    }

    /// Is it below zero?
    pub fn is_negative(self) -> bool {
        match self {
            Num::Exact(d) => d.is_sign_negative() && !d.is_zero(),
            Num::Float(f) => f < 0.0,
        }
    }

    /// Minus it.
    pub fn negate(self) -> Num {
        match self {
            Num::Exact(d) => Num::Exact(-d),
            Num::Float(f) => Num::Float(-f),
        }
    }

    /// Is it a whole number?
    pub fn is_whole(self) -> bool {
        match self {
            Num::Exact(d) => d.fract().is_zero(),
            Num::Float(f) => f.is_finite() && f == f.floor(),
        }
    }

    /// `a + b`, rounded to the 15 digits the bigger of the two has, so what's left after taking away is exact:
    /// 1 − 0.9 − 0.1 is 0 (as 0.20.4's `plus`).
    pub fn plus(self, b: Num) -> Num {
        if let (Num::Exact(x), Num::Exact(y)) = (self, b) {
            if let Some(r) = x.checked_add(y) {
                let big = x.abs().max(y.abs());
                if r.is_zero() || big.is_zero() {
                    return Num::Exact(r.normalize());
                }
                let place = DIGITS as i64 - 1 - lead(big);
                return Num::Exact(
                    round_to_place(r, place, RoundingStrategy::MidpointNearestEven).normalize(),
                );
            }
        }
        let (a, b) = (self.f64(), b.f64());
        let r = a + b;
        let big = a.abs().max(b.abs());
        if r == 0.0 || big == 0.0 || !r.is_finite() || !big.is_finite() {
            return Num::Float(r);
        }
        // the bigger number's first digit, counted from its shortest form
        let lead_digit = sci_parts(big).map_or(0, |(_, e)| e);
        let place = DIGITS as i64 - 1 - lead_digit;
        let rounded = round_f64_to_place(r, place);
        Num::Float(if rounded == 0.0 { 0.0 } else { rounded })
    }

    /// `a × b`.
    pub fn times(self, b: Num) -> Num {
        if let (Num::Exact(x), Num::Exact(y)) = (self, b) {
            if let Some(r) = x.checked_mul(y).filter(|r| fits(*r, x, y)) {
                return Num::Exact(r);
            }
        }
        Num::Float(self.f64() * b.f64())
    }

    /// `a ÷ b`; dividing by 0 has no answer.
    pub fn over(self, b: Num) -> Result<Num, Why> {
        if b.is_zero() {
            return Err(Why::DivideByZero);
        }
        if let (Num::Exact(x), Num::Exact(y)) = (self, b) {
            if let Some(r) = x.checked_div(y).filter(|r| fits(*r, x, y)) {
                return Ok(Num::Exact(r));
            }
        }
        Ok(Num::Float(self.f64() / b.f64()))
    }

    /// `a ^ e`: exact for whole powers while it fits; 0 to a minus power is 1 ÷ 0.
    pub fn pow(self, e: Num) -> Result<Num, Why> {
        if self.is_zero() && e.is_negative() {
            return Err(Why::DivideByZero);
        }
        if let (Num::Exact(x), Num::Exact(y)) = (self, e) {
            if y.fract().is_zero() {
                if let Some(n) = y.to_i64().filter(|n| n.abs() <= 400) {
                    let up = x.checked_powi(n.abs());
                    let r = match up {
                        Some(p) if n >= 0 => Some(p),
                        Some(p) if !p.is_zero() => Decimal::ONE.checked_div(p),
                        _ => None,
                    };
                    if let Some(r) = r.filter(|r| fits(*r, x, Decimal::ONE)) {
                        return Ok(Num::Exact(r));
                    }
                }
            }
        }
        Ok(Num::Float(self.f64().powf(e.f64())))
    }

    /// The answer as people see it: 15 significant digits, kept exact when it can be. Not a number, or past the
    /// biggest number there is, is a problem.
    pub fn tidy(self) -> Result<Num, Why> {
        match self {
            Num::Exact(d) => Ok(Num::Exact(
                sig_round(d, DIGITS, RoundingStrategy::MidpointNearestEven).normalize(),
            )),
            Num::Float(f) => {
                if f.is_nan() {
                    return Err(Why::NotANumber);
                }
                if f.is_infinite() {
                    return Err(Why::TooBig);
                }
                if f == 0.0 {
                    return Ok(Num::ZERO);
                }
                // 15 significant digits (rounding can carry the biggest number over the top, so check after it)
                let s = format!("{:.*e}", (DIGITS - 1) as usize, f);
                let r: f64 = s.parse().map_err(|_| Why::NotANumber)?;
                if r.is_infinite() {
                    return Err(Why::TooBig);
                }
                Ok(Num::from_f64(r))
            }
        }
    }
}

/// Whether an exact answer kept all its digits: a decimal has 28 places, so an answer below about 10⁻¹³ (or one
/// that came out 0 from numbers that weren't) would have lost some, and is worked out in floating point instead.
fn fits(r: Decimal, x: Decimal, y: Decimal) -> bool {
    if r.is_zero() {
        return x.is_zero() || y.is_zero();
    }
    lead(r) >= -13
}

/// The power of ten of `d`'s first digit (1234 → 3, 0.05 → −2). `d` is not zero.
pub fn lead(d: Decimal) -> i64 {
    let m = d.mantissa().unsigned_abs();
    let digits = m.checked_ilog10().map_or(1, |l| l as i64 + 1);
    digits - 1 - i64::from(d.scale())
}

/// `d` rounded to `place` decimal places (a minus place rounds to tens, hundreds...).
fn round_to_place(d: Decimal, place: i64, how: RoundingStrategy) -> Decimal {
    if place >= 0 {
        let p = u32::try_from(place.min(28)).unwrap_or(28);
        return d.round_dp_with_strategy(p, how);
    }
    let Some(factor) = Decimal::TEN.checked_powi(-place) else {
        return Decimal::ZERO;
    };
    d.checked_div(factor)
        .map(|q| q.round_dp_with_strategy(0, how))
        .and_then(|q| q.checked_mul(factor))
        .unwrap_or(d)
}

/// `d` to `digits` significant digits.
pub fn sig_round(d: Decimal, digits: u32, how: RoundingStrategy) -> Decimal {
    if d.is_zero() {
        return Decimal::ZERO;
    }
    let place = i64::from(digits) - 1 - lead(d);
    round_to_place(d, place, how)
}

fn round_f64_to_place(v: f64, place: i64) -> f64 {
    // through the exact decimal digits of v, rounded half-even as 0.20.4's BigDecimal
    if (-300..=300).contains(&place) {
        if let Some(d) = Decimal::from_f64_retain(v) {
            return round_to_place(d, place, RoundingStrategy::MidpointNearestEven)
                .to_f64()
                .unwrap_or(v);
        }
        let p = 10f64.powi(i32::try_from(place).unwrap_or(0));
        return (v * p).round() / p;
    }
    v
}

/// A float's shortest form as its first digits and power of ten: 1.5e20 → ("15", 20).
pub fn sci_parts(v: f64) -> Option<(String, i64)> {
    if !v.is_finite() || v == 0.0 {
        return None;
    }
    let s = format!("{:e}", v.abs());
    let (m, e) = s.split_once('e')?;
    let digits: String = m.chars().filter(char::is_ascii_digit).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    Some((digits.to_string(), e.parse().ok()?))
}

/// A float as an exact decimal, by its shortest form, when a decimal holds it.
fn exact_from_f64(v: f64) -> Option<Decimal> {
    if !v.is_finite() {
        return None;
    }
    if v == 0.0 {
        return Some(Decimal::ZERO);
    }
    let a = v.abs();
    // all 15 digits must fit in a decimal's 28 places
    if !(1e-13..7.9e28).contains(&a) {
        return None;
    }
    let s = format!("{v:e}");
    Decimal::from_scientific(&s)
        .ok()
        .or_else(|| Decimal::from_f64(v))
        .map(|d| d.normalize())
}

/// A typed number ("12.5", "1.5E20", "2.5E-3") as a number: exact when it fits.
pub fn parse(s: &str) -> Option<Num> {
    let t = s.replace('−', "-");
    if t.contains(['E', 'e']) {
        if let Ok(d) = Decimal::from_scientific(&t) {
            if d.is_zero() || lead(d) >= -13 {
                return Some(Num::Exact(d.normalize()));
            }
        }
    } else if let Ok(d) = Decimal::from_str_exact(&t) {
        if d.is_zero() || lead(d) >= -13 {
            return Some(Num::Exact(d));
        }
    }
    t.parse::<f64>().ok().map(Num::Float)
}

/// 0.20.4's `Calc.tidy` on floating point: 15 significant digits (not a number and infinity stay as they are).
pub fn tidy(v: f64) -> f64 {
    if !v.is_finite() {
        return v;
    }
    Num::Float(v).tidy().map_or(v, Num::f64)
}

/// 0.20.4's `Calc.plus` on floating point: `a + b` rounded to the bigger one's 15 digits.
pub fn plus(a: f64, b: f64) -> f64 {
    Num::Float(a).plus(Num::Float(b)).f64()
}

/// Money to the cent, rounded the way people do (0.125 is 0.13), from the number as it reads.
pub fn cents(v: f64) -> f64 {
    let Some(Num::Exact(d)) = Some(Num::from_f64(v)) else {
        return (v * 100.0).round() / 100.0;
    };
    d.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
        .to_f64()
        .unwrap_or(v)
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic
)]
mod tests {
    use super::*;
    use std::str::FromStr;

    fn d(s: &str) -> Num {
        parse(s).unwrap()
    }

    #[test]
    fn exact_where_it_can_be() {
        assert_eq!(d("0.1").plus(d("0.2")), d("0.3"));
        assert_eq!(d("1").plus(d("-0.9")).plus(d("-0.1")), Num::ZERO);
        assert_eq!(
            d("1").over(d("3")).unwrap().times(d("3")).tidy().unwrap(),
            d("1")
        );
        assert_eq!(lead(Decimal::from(1234)), 3);
        assert_eq!(lead(Decimal::from_str("0.05").unwrap()), -2);
        assert!(matches!(d("1.7976931348623157E308"), Num::Float(_)));
        assert!(matches!(d("2").pow(d("100")).unwrap(), Num::Float(_)));
        assert_eq!(d("2").pow(d("10")).unwrap(), d("1024"));
        assert_eq!(d("4").pow(d("-1")).unwrap(), d("0.25"));
    }
}
