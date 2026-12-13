//! The region's number marks (0.20.4's `CalcFormat`): inside, the calculator writes "." for the point and "," for
//! thousands; on screen, the region's marks (Settings › Format, the same as every Plenty app).

/// Thousands marks that read clearly.
const GROUPS: [char; 6] = [',', '.', ' ', '\u{a0}', '\u{202f}', '’'];

/// The region's decimal and thousands marks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Marks {
    /// "." or ",".
    pub decimal: char,
    /// A thousands mark that differs from the decimal.
    pub group: char,
}

impl Default for Marks {
    fn default() -> Self {
        Marks {
            decimal: '.',
            group: ',',
        }
    }
}

impl Marks {
    /// A region's marks kept to ones that read clearly: "." or "," for the point, a thousands mark that differs.
    pub fn clean(decimal: char, thousands: char) -> Marks {
        let d = if decimal == '.' || decimal == ',' {
            decimal
        } else {
            '.'
        };
        let mut g = if GROUPS.contains(&thousands) {
            thousands
        } else {
            ','
        };
        if g == d {
            g = if d == ',' { '.' } else { ',' };
        }
        Marks {
            decimal: d,
            group: g,
        }
    }

    /// "1,284.5" (as the calculator writes it inside) in the region's marks: "1.284,5" in Germany.
    pub fn shown(&self, s: &str) -> String {
        if self.decimal == '.' && self.group == ',' {
            return s.to_string();
        }
        crate::show::marks(s, self.decimal, self.group)
    }

    /// Typed or pasted text in the region's marks back to how the calculator reads it ("." for the point, thousands
    /// marks left out). Where the region writes a decimal comma, a "." is still taken as the point (many keyboards
    /// only have a "."), unless it's plainly a thousands mark: 1 to 3 digits (not starting with 0) before it and
    /// exactly 3 after, as in 1.284 or 12.500.000.
    pub fn to_plain(&self, s: &str) -> String {
        let c: Vec<char> = s.chars().collect();
        let digit = |i: Option<usize>| i.and_then(|i| c.get(i)).is_some_and(char::is_ascii_digit);
        let between = |i: usize| digit(i.checked_sub(1)) && digit(Some(i + 1));
        if self.decimal == '.' {
            if self.group == ',' {
                return s.to_string();
            }
            return c
                .iter()
                .enumerate()
                .filter(|(i, ch)| !(**ch == self.group && between(*i)))
                .map(|(_, ch)| *ch)
                .collect();
        }
        let mut out = String::with_capacity(s.len());
        for (i, &ch) in c.iter().enumerate() {
            if ch == ',' {
                out.push('.');
            } else if (ch == '.' && thousands_dot(&c, i))
                || (ch != '.' && ch == self.group && between(i))
            {
                // a thousands mark: left out
            } else {
                out.push(ch);
            }
        }
        out
    }

    /// A typed number in the region's marks, or None.
    pub fn number(&self, s: &str) -> Option<f64> {
        let plain: String = self
            .to_plain(s.trim())
            .chars()
            .filter(|c| *c != ',')
            .collect();
        let plain = plain.replace('−', "-");
        if plain.is_empty() {
            return None;
        }
        plain.parse::<f64>().ok().filter(|v| v.is_finite())
    }
}

fn thousands_dot(c: &[char], i: usize) -> bool {
    let after = c
        .get(i + 1..)
        .unwrap_or(&[])
        .iter()
        .take_while(|x| x.is_ascii_digit())
        .count();
    if after != 3 {
        return false;
    }
    let before: Vec<char> = c
        .get(..i)
        .unwrap_or(&[])
        .iter()
        .rev()
        .take_while(|x| x.is_ascii_digit())
        .copied()
        .collect();
    if before.is_empty() {
        return false;
    }
    // 12.500.000: the dot before this one was a thousands mark too
    let earlier = i.checked_sub(before.len() + 1).and_then(|e| c.get(e));
    if earlier == Some(&'.') && before.len() == 3 {
        return true;
    }
    (1..=3).contains(&before.len()) && before.last() != Some(&'0')
}
