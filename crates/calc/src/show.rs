//! Showing numbers and sums (0.20.4's `Calc.format`, `keysFor`, `show`). Inside, the calculator always writes "." for
//! the point and "," for thousands; [`marks`] turns them into the region's.

use rust_decimal::{Decimal, RoundingStrategy};

use crate::num::{lead, sci_parts, sig_round, Num};
use crate::{is_digit_key, is_op, EXP, SUB};

/// A number as its digits and the power of ten of the first one, from its shortest form: −1.5e20 → (true, "15", 20).
fn parts(v: &Num) -> Option<(bool, String, i64)> {
    match *v {
        Num::Exact(d) => {
            if d.is_zero() {
                return None;
            }
            let n = d.normalize();
            let digits = n.mantissa().unsigned_abs().to_string();
            let digits = digits.trim_end_matches('0');
            Some((n.is_sign_negative(), digits.to_string(), lead(n)))
        }
        Num::Float(f) => sci_parts(f).map(|(digits, e)| (f < 0.0, digits, e)),
    }
}

/// Rounds a digit string to `keep` digits, half up: ("15999", 3) → ("160", carried false); ("999", 2) → ("10", true).
fn round_digits(digits: &str, keep: usize) -> (String, bool) {
    if digits.len() <= keep {
        return (digits.to_string(), false);
    }
    let mut d: Vec<u8> = digits.bytes().take(keep).map(|b| b - b'0').collect();
    let up = digits.as_bytes().get(keep).is_some_and(|b| *b >= b'5');
    let mut carried = false;
    if up {
        let mut i = d.len();
        loop {
            if i == 0 {
                d.insert(0, 1);
                d.truncate(keep);
                carried = true;
                break;
            }
            i -= 1;
            if let Some(x) = d.get_mut(i) {
                if *x == 9 {
                    *x = 0;
                } else {
                    *x += 1;
                    break;
                }
            }
        }
    }
    (d.iter().map(|x| char::from(b'0' + x)).collect(), carried)
}

fn group(whole: &str) -> String {
    let n = whole.len();
    let mut out = String::with_capacity(n + n / 3);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (n - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// `v` for the screen: grouped thousands (1,284), up to `places` decimal places (None: as many as it needs, up to
/// 10), and very big or very small numbers as 1.5E20 (10 significant digits). Rounds the way people do it (2.5 to no
/// places is 3; 1.005 to 2 places is 1.01).
pub fn format(v: &Num, places: Option<u32>, grouped: bool) -> String {
    match *v {
        Num::Float(f) if f.is_nan() => return "0".into(),
        Num::Float(f) if f.is_infinite() => {
            return if f > 0.0 {
                "∞".into()
            } else {
                "−∞".into()
            }
        }
        _ => {}
    }
    let Some((neg, digits, e)) = parts(v) else {
        return "0".into();
    };
    let sign = if neg { "−" } else { "" };
    if !(-9..15).contains(&e) {
        let (d, carried) = round_digits(&digits, 10);
        let e = if carried { e + 1 } else { e };
        let d = d.trim_end_matches('0');
        let d = if d.is_empty() { "0" } else { d };
        let (first, rest) = d.split_at(1.min(d.len()));
        let mant = if rest.is_empty() {
            first.to_string()
        } else {
            format!("{first}.{rest}")
        };
        let exp = if e < 0 {
            format!("−{}", -e)
        } else {
            e.to_string()
        };
        return format!("{sign}{mant}E{exp}");
    }
    // the number as it reads (its shortest form) as an exact decimal, rounded half up
    let s = format!("{}{}", if neg { "-" } else { "" }, plain(&digits, e));
    let Ok(d) = s.parse::<Decimal>() else {
        return "0".into();
    };
    let mut r =
        d.round_dp_with_strategy(places.unwrap_or(10), RoundingStrategy::MidpointAwayFromZero);
    match places {
        None => r = r.normalize(),
        Some(p) => r.rescale(p),
    }
    let neg = r.is_sign_negative() && !r.is_zero();
    let text = r.abs().to_string();
    let (whole, frac) = text.split_once('.').unwrap_or((&text, ""));
    let whole = if grouped {
        group(whole)
    } else {
        whole.to_string()
    };
    format!(
        "{}{whole}{}",
        if neg { "−" } else { "" },
        if frac.is_empty() {
            String::new()
        } else {
            format!(".{frac}")
        }
    )
}

/// Digits and the power of ten of the first, written out plainly: ("125", 1) → "12.5"; ("5", −3) → "0.005".
fn plain(digits: &str, e: i64) -> String {
    let n = digits.len() as i64;
    if e < 0 {
        format!(
            "0.{}{digits}",
            "0".repeat(usize::try_from(-e - 1).unwrap_or(0))
        )
    } else if e + 1 >= n {
        format!(
            "{digits}{}",
            "0".repeat(usize::try_from(e + 1 - n).unwrap_or(0))
        )
    } else {
        let at = usize::try_from(e + 1).unwrap_or(0);
        let (a, b) = digits.split_at(at.min(digits.len()));
        format!("{a}.{b}")
    }
}

/// The keys for a number (an answer used again): −12.5 as ["−", "1", "2", ".", "5"], 1.5E20 with E; its shortest form,
/// every digit kept.
pub fn keys_for(v: &Num) -> Vec<String> {
    let Some((neg, digits, e)) = parts(v) else {
        return vec!["0".into()];
    };
    let s = if !(-9..15).contains(&e) {
        let (first, rest) = digits.split_at(1.min(digits.len()));
        format!(
            "{first}{}E{e}",
            if rest.is_empty() {
                String::new()
            } else {
                format!(".{rest}")
            }
        )
    } else {
        plain(&digits, e)
    };
    let mut out: Vec<String> = if neg { vec![SUB.into()] } else { vec![] };
    out.extend(s.chars().map(|c| {
        if c == '-' {
            SUB.to_string()
        } else {
            c.to_string()
        }
    }));
    out
}

/// How the keys read on screen: "sin(30) + 2" with spaces round the operators, thousands grouped.
pub fn show(keys: &[String], grouped: bool) -> String {
    let mut sb = String::new();
    let mut digits = String::new();
    let flush = |digits: &mut String, sb: &mut String| {
        if digits.is_empty() {
            return;
        }
        let s = std::mem::take(digits);
        if !grouped {
            sb.push_str(&s);
            return;
        }
        let (whole, rest) = match s.split_once('.') {
            Some((w, r)) => (w.to_string(), format!(".{r}")),
            None => (s.clone(), String::new()),
        };
        if whole.len() > 3 && !whole.contains('E') {
            sb.push_str(&group(&whole));
        } else {
            sb.push_str(&whole);
        }
        sb.push_str(&rest);
    };
    for (i, k) in keys.iter().enumerate() {
        if is_digit_key(k) {
            digits.push_str(k);
            continue;
        }
        flush(&mut digits, &mut sb);
        let prev = i.checked_sub(1).and_then(|p| keys.get(p));
        let unary = k == SUB && prev.is_none_or(|p| is_op(p) || p.ends_with('(') || p == EXP);
        if k == crate::ADD || k == crate::MUL || k == crate::DIV || (k == SUB && !unary) {
            sb.push(' ');
            sb.push_str(k);
            sb.push(' ');
        } else {
            sb.push_str(k);
        }
    }
    flush(&mut digits, &mut sb);
    sb.trim().to_string()
}

/// Writes "." and "," as the region's decimal and thousands marks ("1,234.5" → "1.234,5" for Germany).
pub fn marks(s: &str, decimal: char, thousands: char) -> String {
    s.chars()
        .map(|c| match c {
            '.' => decimal,
            ',' => thousands,
            c => c,
        })
        .collect()
}

/// A number to `digits` significant digits, rounded half up (for tools that show fewer digits).
pub fn significant(v: &Num, digits: u32) -> Num {
    match *v {
        Num::Exact(d) => Num::Exact(sig_round(d, digits, RoundingStrategy::MidpointAwayFromZero)),
        Num::Float(_) => *v,
    }
}
