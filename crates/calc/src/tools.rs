//! The sums behind the tools (0.20.4's `Tools.kt`, `Fractions` and `Rates`), on floating point tidied to 15 digits
//! exactly as 0.20.4 does, so every answer is the same.

use jiff::civil::Date;
use jiff::{ToSpan, Unit};

use crate::num::{plus, tidy};
use crate::show::format;
use crate::Num;

/// GST: the amount without it, the GST, and the amount with it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gst {
    /// Without GST.
    pub excluding: f64,
    /// The GST.
    pub gst: f64,
    /// With GST.
    pub including: f64,
}

/// `amount` with GST at `rate` percent: `includes` means the amount already has GST in it (find the GST in it).
pub fn gst(amount: f64, rate: f64, includes: bool) -> Gst {
    let r = rate / 100.0;
    if includes {
        let ex = amount / (1.0 + r);
        Gst {
            excluding: tidy(ex),
            gst: plus(amount, -ex),
            including: amount,
        }
    } else {
        let g = amount * r;
        Gst {
            excluding: amount,
            gst: tidy(g),
            including: plus(amount, g),
        }
    }
}

/// `p` percent of `of`: 15% of 80 is 12.
pub fn percent_of(p: f64, of: f64) -> f64 {
    tidy(of * p / 100.0)
}

/// `part` as a percentage of `whole`: 12 is 15% of 80. Not a number when `whole` is 0.
pub fn what_percent(part: f64, whole: f64) -> f64 {
    if whole == 0.0 {
        f64::NAN
    } else {
        tidy(part / whole * 100.0)
    }
}

/// The percentage change from `from` to `to`: 80 to 100 is a 25% rise. Not a number from 0.
pub fn change(from: f64, to: f64) -> f64 {
    if from == 0.0 {
        f64::NAN
    } else {
        tidy((to - from) / from.abs() * 100.0)
    }
}

/// A discount: what you pay and what you save.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Discount {
    /// What you pay.
    pub pay: f64,
    /// What you save.
    pub save: f64,
}

/// `price` with `percent_off` taken off.
pub fn discount(price: f64, percent_off: f64) -> Discount {
    let save = tidy(price * percent_off / 100.0);
    Discount {
        pay: plus(price, -save),
        save,
    }
}

/// Tip and split.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Split {
    /// The tip.
    pub tip: f64,
    /// The bill and tip.
    pub total: f64,
    /// Each person's share.
    pub each: f64,
}

/// `bill` plus a `tip_percent` tip, shared by `people`. `round_up`: each share goes up to the next whole dollar
/// (the tip grows to match).
pub fn split(bill: f64, tip_percent: f64, people: i32, round_up: bool) -> Split {
    let n = f64::from(people.max(1));
    let tip = bill * tip_percent / 100.0;
    let total = bill + tip;
    if !round_up {
        return Split {
            tip: tidy(tip),
            total: tidy(total),
            each: tidy(total / n),
        };
    }
    // 33.3333 rounds to 34; 34.00000000001 (noise) stays 34
    let each = (tidy(total / n) - 1e-9).ceil();
    let new_total = each * n;
    Split {
        tip: plus(new_total, -bill),
        total: new_total,
        each,
    }
}

/// From one date to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Between {
    /// Days.
    pub days: i64,
    /// Whole weeks.
    pub weeks: i64,
    /// Days after the whole weeks.
    pub week_days: i64,
    /// Years, months and days (as Java's `Period.between`).
    pub years: i64,
    /// Months after the years.
    pub months: i64,
    /// Days after the months.
    pub period_days: i64,
    /// Monday to Friday (public holidays aren't known, so they aren't taken off).
    pub working_days: i64,
}

/// From `a` to `b` (either order). `include_end`: count the last day too (Monday to Friday is 5 days, not 4).
pub fn between(a: Date, b: Date, include_end: bool) -> Option<Between> {
    let (start, end0) = if a <= b { (a, b) } else { (b, a) };
    let end = if include_end {
        end0.tomorrow().ok()?
    } else {
        end0
    };
    let days = i64::from(start.until((Unit::Day, end)).ok()?.get_days());
    let mut working = (days / 7) * 5;
    let mut d = start.checked_add(((days / 7) * 7).days()).ok()?;
    while d < end {
        if !matches!(
            d.weekday(),
            jiff::civil::Weekday::Saturday | jiff::civil::Weekday::Sunday
        ) {
            working += 1;
        }
        d = d.tomorrow().ok()?;
    }
    let p = start.until((Unit::Year, end)).ok()?;
    Some(Between {
        days,
        weeks: days / 7,
        week_days: days % 7,
        years: i64::from(p.get_years()),
        months: i64::from(p.get_months()),
        period_days: i64::from(p.get_days()),
        working_days: working,
    })
}

/// `date` moved by the given amounts: forward, or back when `back` (years, then months, weeks, days, as Java's).
pub fn add(date: Date, years: i32, months: i32, weeks: i32, days: i32, back: bool) -> Option<Date> {
    let s: i64 = if back { -1 } else { 1 };
    date.checked_add((s * i64::from(years)).years())
        .ok()?
        .checked_add((s * i64::from(months)).months())
        .ok()?
        .checked_add((s * i64::from(weeks)).weeks())
        .ok()?
        .checked_add((s * i64::from(days)).days())
        .ok()
}

/// A loan.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Loan {
    /// Each repayment.
    pub repayment: f64,
    /// How many repayments.
    pub count: i64,
    /// All repayments.
    pub total: f64,
    /// The interest.
    pub interest: f64,
}

/// A loan of `amount` at `rate_percent` a year over `years`, paid `per_year` times a year: the same repayment every
/// time, interest on what's left.
pub fn loan(amount: f64, rate_percent: f64, years: f64, per_year: i32) -> Option<Loan> {
    let n = (years * f64::from(per_year)).round();
    if amount <= 0.0 || n <= 0.0 || rate_percent < 0.0 || !n.is_finite() || n > 1e6 {
        return None;
    }
    let r = rate_percent / 100.0 / f64::from(per_year);
    let pay = if r == 0.0 {
        amount / n
    } else {
        amount * r / (1.0 - (1.0 + r).powf(-n))
    };
    let total = pay * n;
    Some(Loan {
        repayment: tidy(pay),
        count: n as i64,
        total: tidy(total),
        interest: plus(total, -amount),
    })
}

/// Savings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Savings {
    /// What's there at the end.
    pub balance: f64,
    /// What went in.
    pub deposited: f64,
    /// The interest earned.
    pub interest: f64,
}

/// `start` plus `deposit` put in `per_year` times a year for `years`, earning `rate_percent` a year, added each time
/// a deposit goes in (deposits at the end of each period).
pub fn savings(
    start: f64,
    deposit: f64,
    rate_percent: f64,
    years: f64,
    per_year: i32,
) -> Option<Savings> {
    let n = (years * f64::from(per_year)).round();
    if n < 0.0 || rate_percent < 0.0 || per_year <= 0 || !n.is_finite() || n > 1e6 {
        return None;
    }
    let r = rate_percent / 100.0 / f64::from(per_year);
    let growth = (1.0 + r).powf(n);
    let balance = start * growth
        + if r == 0.0 {
            deposit * n
        } else {
            deposit * (growth - 1.0) / r
        };
    let deposited = start + deposit * n;
    Some(Savings {
        balance: tidy(balance),
        deposited: tidy(deposited),
        interest: plus(balance, -deposited),
    })
}

/// What a unit price is measured in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Grams.
    G,
    /// Kilograms.
    Kg,
    /// Millilitres.
    Ml,
    /// Litres.
    L,
    /// Each.
    Each,
}

impl Measure {
    /// As it reads.
    pub fn label(self) -> &'static str {
        match self {
            Measure::G => "g",
            Measure::Kg => "kg",
            Measure::Ml => "mL",
            Measure::L => "L",
            Measure::Each => "each",
        }
    }
    fn to_base(self) -> f64 {
        match self {
            Measure::Kg | Measure::L => 1000.0,
            _ => 1.0,
        }
    }
    /// 0 weight, 1 volume, 2 each: only the same kind compare.
    pub fn kind(self) -> i32 {
        match self {
            Measure::G | Measure::Kg => 0,
            Measure::Ml | Measure::L => 1,
            Measure::Each => 2,
        }
    }
}

/// The price per gram, per millilitre or each. None without a price or a size.
pub fn per_base(price: f64, size: f64, measure: Measure) -> Option<f64> {
    if price < 0.0 || size <= 0.0 {
        None
    } else {
        Some(price / (size * measure.to_base()))
    }
}

/// How a price per base unit reads: per 100 g, per 1 kg, per 100 mL, per 1 L, or each.
pub fn per_shown(per_base: f64, measure: Measure, big: bool) -> f64 {
    if measure.kind() == 2 {
        per_base
    } else {
        per_base * if big { 1000.0 } else { 100.0 }
    }
}

/// Which of `items` (price per base, and kind) is cheapest: only items measured the same way are compared.
pub fn cheapest(items: &[(Option<f64>, i32)]) -> Option<usize> {
    let mut kinds: Vec<i32> = items
        .iter()
        .filter(|i| i.0.is_some())
        .map(|i| i.1)
        .collect();
    kinds.dedup();
    kinds.sort_unstable();
    kinds.dedup();
    if kinds.len() != 1 {
        return None;
    }
    let priced: Vec<(usize, f64)> = items
        .iter()
        .enumerate()
        .filter_map(|(i, x)| x.0.map(|p| (i, p)))
        .collect();
    if priced.len() < 2 {
        return None;
    }
    priced
        .iter()
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|x| x.0)
}

/// A trip's fuel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trip {
    /// Fuel used.
    pub fuel: f64,
    /// What it costs.
    pub cost: f64,
    /// Each person's share.
    pub each: f64,
}

/// Metric: `distance` km at `used` L/100 km, `price` a litre. Imperial: miles, mpg and a gallon. `both`: there and
/// back. Shared by `people`.
pub fn trip(
    distance: f64,
    used: f64,
    price: f64,
    both: bool,
    people: i32,
    metric: bool,
) -> Option<Trip> {
    if distance < 0.0 || used <= 0.0 || price < 0.0 {
        return None;
    }
    let d = distance * if both { 2.0 } else { 1.0 };
    let fuel = if metric { d * used / 100.0 } else { d / used };
    let cost = fuel * price;
    Some(Trip {
        fuel: tidy(fuel),
        cost: tidy(cost),
        each: tidy(cost / f64::from(people.max(1))),
    })
}

/// `text` as a whole number in `base` (2, 8, 10 or 16), or None. Spaces are allowed; up to 63 bits, or a minus.
pub fn parse_base(text: &str, base: u32) -> Option<i64> {
    let t: String = text.chars().filter(|c| *c != ' ' && *c != '_').collect();
    let t = if base == 16 {
        t.strip_prefix("0x")
            .or_else(|| t.strip_prefix("0X"))
            .unwrap_or(&t)
            .to_string()
    } else {
        t
    };
    if t.is_empty() || t == "-" {
        return None;
    }
    i64::from_str_radix(&t, base).ok()
}

/// `v` in `base`: binary and hex in groups of 4, hex in capitals, thousands grouped in base 10.
pub fn show_base(v: i64, base: u32) -> String {
    let neg = v < 0;
    let a = v.unsigned_abs();
    let digits = match base {
        2 => format!("{a:b}"),
        8 => format!("{a:o}"),
        16 => format!("{a:X}"),
        _ => a.to_string(),
    };
    let grouped = match base {
        2 | 16 => chunk(&digits, 4, ' '),
        10 => chunk(&digits, 3, ','),
        _ => digits,
    };
    format!("{}{grouped}", if neg { "-" } else { "" })
}

fn chunk(s: &str, n: usize, sep: char) -> String {
    let len = s.chars().count();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (len - i).is_multiple_of(n) {
            out.push(sep);
        }
        out.push(c);
    }
    out
}

/// An answer as a fraction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fraction {
    /// The whole part.
    pub whole: i64,
    /// The top number.
    pub num: i64,
    /// The bottom number.
    pub den: i64,
    /// Below zero.
    pub negative: bool,
}

/// The fraction `v` is, with a bottom number up to `max_den` (0.20.4: 10,000), or None (π, 0.1234567, 2).
pub fn fraction(v: f64, max_den: i64) -> Option<Fraction> {
    if !v.is_finite() || v.abs() >= 1e12 {
        return None;
    }
    let a = v.abs();
    let w = a.floor();
    let frac = a - w;
    if frac < 1e-12 {
        return None;
    }
    // continued fractions: the best fraction for each size of bottom number
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut x = frac;
    for _ in 0..40 {
        let ai = x.floor() as i64;
        let h2 = ai.checked_mul(h1)?.checked_add(h0)?;
        let k2 = ai.checked_mul(k1)?.checked_add(k0)?;
        if k2 > max_den {
            return None;
        }
        (h0, h1, k0, k1) = (h1, h2, k1, k2);
        if (frac - h1 as f64 / k1 as f64).abs() <= 1e-12 * a.max(1.0) {
            return Some(Fraction {
                whole: w as i64,
                num: h1,
                den: k1,
                negative: v < 0.0,
            });
        }
        let rest = x - ai as f64;
        if rest < 1e-15 {
            return None;
        }
        x = 1.0 / rest;
    }
    None
}

/// "1 1/2" (mixed) or "3/2", with a − for a minus.
pub fn show_fraction(f: &Fraction, mixed: bool, grouped: bool) -> String {
    let sign = if f.negative { "−" } else { "" };
    let n = |x: i64| format(&Num::int(x), Some(0), grouped);
    if mixed || f.whole == 0 {
        if f.whole == 0 {
            format!("{sign}{}/{}", f.num, f.den)
        } else {
            format!("{sign}{} {}/{}", n(f.whole), f.num, f.den)
        }
    } else {
        format!("{sign}{}/{}", n(f.whole * f.den + f.num), f.den)
    }
}

/// Currency rates from Frankfurter: one euro in every other currency.
pub mod rates {
    use std::collections::BTreeMap;

    /// Where they come from (https only).
    pub const URL: &str = "https://api.frankfurter.dev/v2/rates?base=EUR";

    /// Gold, silver and the like come as currencies too; they aren't money you'd convert to.
    const NOT_MONEY: [&str; 11] = [
        "XAU", "XAG", "XPT", "XPD", "XDR", "BTC", "ETH", "SOL", "XRP", "USDT", "USDC",
    ];

    /// The rates, and the newest date among them.
    #[derive(Debug, Clone, PartialEq)]
    pub struct Parsed {
        /// Code to rate (EUR is 1).
        pub rates: BTreeMap<String, f64>,
        /// "2026-12-05", or "".
        pub date: String,
    }

    fn is_code(s: &str) -> bool {
        s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase())
    }

    fn is_date(s: &str) -> bool {
        let b = s.as_bytes();
        b.len() == 10
            && b.iter().enumerate().all(|(i, c)| {
                if i == 4 || i == 7 {
                    *c == b'-'
                } else {
                    c.is_ascii_digit()
                }
            })
    }

    /// The answer from [`URL`]: a list of {"date", "base", "quote", "rate"}. Anything odd (a bad code, a rate that
    /// isn't above 0, another base) is skipped; None if nothing usable is left.
    pub fn parse(json: &str) -> Option<Parsed> {
        if json.len() > 2_000_000 {
            return None;
        }
        let list: Vec<serde_json::Value> = serde_json::from_str(json).ok()?;
        let mut rates = BTreeMap::new();
        let mut date = String::new();
        for o in &list {
            let s = |k: &str| o.get(k).and_then(|v| v.as_str()).map(str::to_string);
            let (Some(base), Some(quote)) = (s("base").map(|b| b.to_uppercase()), s("quote"))
            else {
                continue;
            };
            let Some(rate) = o.get("rate").and_then(serde_json::Value::as_f64) else {
                continue;
            };
            let quote_up = quote.to_uppercase();
            // as 0.20.4: a code must already be capitals
            if base != "EUR"
                || !is_code(&quote)
                || NOT_MONEY.contains(&quote_up.as_str())
                || rate.is_nan()
                || rate <= 0.0
                || !rate.is_finite()
            {
                continue;
            }
            rates.insert(quote_up, rate);
            if let Some(d) = s("date").filter(|d| is_date(d) && *d > date) {
                date = d;
            }
        }
        rates.insert("EUR".into(), 1.0);
        (rates.len() >= 2).then_some(Parsed { rates, date })
    }
}
