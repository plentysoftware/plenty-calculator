//! Pasting (0.20.4's `Calc.fromText`): copied text as keys, a number ("$1,284.50", "−12", "1.5e-3") or a sum
//! ("(2+3)*4", "200 + 10%", "2×π"). Spaces, thousands commas, currency signs, hidden characters and an "=" at
//! either end are left out; anything else that isn't part of a sum means it isn't one.

use crate::{
    ADD, ANS, CLOSE, DIV, EXP, E_KEY, FACT, MAX_KEYS, MUL, OPEN, PCT, PI_KEY, POW, SQUARE, SUB,
};

/// Pasted text this long isn't a sum (and isn't worth reading through).
pub const MAX_PASTE: usize = 1000;

/// What pasting gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pasted {
    /// The keys.
    Keys(Vec<String>),
    /// "That's too long to paste"
    TooLong,
    /// "What you copied isn't a number or a sum"
    NotASum,
}

const WORDS: [(&str, &str); 17] = [
    ("sin⁻¹(", "sin⁻¹("),
    ("cos⁻¹(", "cos⁻¹("),
    ("tan⁻¹(", "tan⁻¹("),
    ("asin(", "sin⁻¹("),
    ("acos(", "cos⁻¹("),
    ("atan(", "tan⁻¹("),
    ("sin(", "sin("),
    ("cos(", "cos("),
    ("tan(", "tan("),
    ("ln(", "ln("),
    ("log(", "log("),
    ("sqrt(", "√("),
    ("√(", "√("),
    ("abs(", "abs("),
    ("exp(", "exp("),
    ("pi", PI_KEY),
    ("ans", ANS),
];

/// Characters Unicode calls "format" (Cf): invisible marks such as zero-width spaces and right-to-left marks.
fn is_format(c: char) -> bool {
    matches!(c as u32,
        0xAD | 0x600..=0x605 | 0x61C | 0x6DD | 0x70F | 0x8E2 | 0x180E | 0x200B..=0x200F | 0x202A..=0x202E
        | 0x2060..=0x2064 | 0x2066..=0x206F | 0xFEFF | 0xFFF9..=0xFFFB | 0x110BD | 0x1BCA0..=0x1BCA3
        | 0x1D173..=0x1D17A | 0xE0001 | 0xE0020..=0xE007F)
}

/// Currency signs (Unicode's Sc).
fn is_currency(c: char) -> bool {
    matches!(c as u32,
        0x24 | 0xA2..=0xA5 | 0x58F | 0x60B | 0x7FE | 0x7FF | 0x9F2 | 0x9F3 | 0x9FB | 0xAF1 | 0xBF9 | 0xE3F | 0x17DB
        | 0x20A0..=0x20C0 | 0xA838 | 0xFDFC | 0xFE69 | 0xFF04 | 0xFFE0 | 0xFFE1 | 0xFFE5 | 0xFFE6)
}

fn is_digit_key(k: Option<&String>) -> bool {
    k.is_some_and(|k| crate::is_digit_key(k))
}

/// Copied text as keys.
pub fn from_text(raw: Option<&str>) -> Pasted {
    let Some(raw) = raw else {
        return Pasted::NotASum;
    };
    if raw.chars().count() > MAX_PASTE {
        return Pasted::TooLong;
    }
    let kept: String = raw
        .chars()
        .filter(|c| {
            !(c.is_whitespace()
                || *c == '\u{a0}'
                || *c == '\u{202f}'
                || is_format(*c)
                || is_currency(*c))
        })
        .collect();
    let s: Vec<char> = kept.trim_matches('=').chars().collect();
    if s.is_empty() {
        return Pasted::NotASum;
    }
    let mut out: Vec<String> = Vec::new();
    let last_run_has_point = |out: &Vec<String>| {
        out.iter()
            .rev()
            .take_while(|k| crate::is_digit_key(k))
            .any(|k| k == ".")
    };
    let at = |i: usize| s.get(i).copied();
    let mut i = 0;
    let mut close_after_number = false;
    while let Some(c) = at(i) {
        let rest: String = s
            .get(i..)
            .unwrap_or(&[])
            .iter()
            .collect::<String>()
            .to_lowercase();
        let word = WORDS.iter().find(|(w, _)| rest.starts_with(w));
        if c.is_ascii_digit() {
            out.push(c.to_string());
        } else if c == '.' {
            // 1.2.3 is a version number or a date, not a sum
            if last_run_has_point(&out) {
                return Pasted::NotASum;
            }
            out.push(".".into());
        } else if c == ',' {
            // 1,284 (thousands) is left out; 1,5 is a decimal point; anything else isn't a sum
            let before = i
                .checked_sub(1)
                .and_then(at)
                .is_some_and(|b| b.is_ascii_digit());
            let run = s
                .get(i + 1..)
                .unwrap_or(&[])
                .iter()
                .take_while(|x| x.is_ascii_digit())
                .count();
            if before && run == 3 {
            } else if before && run > 0 && !last_run_has_point(&out) {
                out.push(".".into());
            } else {
                return Pasted::NotASum;
            }
        } else if (c == 'e' || c == 'E')
            && is_digit_key(out.last())
            && at(i + 1).is_some_and(|n| {
                n.is_ascii_digit()
                    || (matches!(n, '-' | '+' | '−')
                        && at(i + 2).is_some_and(|d| d.is_ascii_digit()))
            })
        {
            out.push(EXP.into());
            let n = at(i + 1).unwrap_or('0');
            if n == '-' || n == '−' {
                out.push(SUB.into());
            }
            if !n.is_ascii_digit() {
                i += 1;
            }
        } else if let Some((w, key)) = word {
            out.push((*key).to_string());
            i += w.chars().count();
            continue;
        } else if c == '√' {
            // √9 is √(9): the bracket closes after the number
            out.push("√(".into());
            close_after_number = true;
            i += 1;
            continue;
        } else {
            let key = match c {
                '+' => ADD,
                '-' | '−' | '–' | '—' => SUB,
                '*' | '×' | 'x' | 'X' | '·' | '∙' => MUL,
                '/' | '÷' | '∕' => DIV,
                '^' => POW,
                '%' => PCT,
                '!' => FACT,
                '²' => SQUARE,
                '(' | '[' => OPEN,
                ')' | ']' => CLOSE,
                'π' => PI_KEY,
                'e' => E_KEY,
                _ => return Pasted::NotASum,
            };
            out.push(key.into());
        }
        i += 1;
        let ends_number =
            is_digit_key(out.last()) || out.last().is_some_and(|k| k == PI_KEY || k == E_KEY);
        if close_after_number
            && ends_number
            && !at(i).is_some_and(|n| n.is_ascii_digit() || n == '.' || n == ',')
        {
            out.push(CLOSE.into());
            close_after_number = false;
        }
        if out.len() > MAX_KEYS {
            return Pasted::TooLong;
        }
    }
    if !out
        .iter()
        .any(|k| (crate::is_digit_key(k) && k != ".") || k == PI_KEY || k == E_KEY || k == ANS)
    {
        return Pasted::NotASum;
    }
    Pasted::Keys(out)
}
