//! The sums behind the tools new in the rewrite (design handover 1.0.0, §6): Pay, Time maths, Power cost, Trip cost
//! (Electric), Paint and materials, Speed distance and time, Ratio and scaling, Statistics, Equations, and Round cash
//! to 5c. Floating point tidied to 15 digits, as the other tools.

use crate::num::tidy;

/// Pay at every period, from `pay` per `per` (hour, day, week, fortnight, month, year): a year is 52 weeks, a month
/// is a year ÷ 12, a day is a week ÷ days a week, an hour is a week ÷ hours a week.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pay {
    /// Hourly.
    pub hourly: f64,
    /// Daily.
    pub daily: f64,
    /// Weekly.
    pub weekly: f64,
    /// Fortnightly.
    pub fortnightly: f64,
    /// Monthly.
    pub monthly: f64,
    /// Yearly.
    pub yearly: f64,
}

/// Pay at every period. None without hours or days.
pub fn pay(amount: f64, per: &str, hours: f64, days: f64) -> Option<Pay> {
    if hours <= 0.0 || days <= 0.0 || !amount.is_finite() {
        return None;
    }
    let weekly = match per {
        "hour" => amount * hours,
        "day" => amount * days,
        "week" => amount,
        "fortnight" => amount / 2.0,
        "month" => amount * 12.0 / 52.0,
        "year" => amount / 52.0,
        _ => return None,
    };
    Some(Pay {
        hourly: tidy(weekly / hours),
        daily: tidy(weekly / days),
        weekly: tidy(weekly),
        fortnightly: tidy(weekly * 2.0),
        monthly: tidy(weekly * 52.0 / 12.0),
        yearly: tidy(weekly * 52.0),
    })
}

/// A shift's minutes worked: finish before start counts as overnight; the unpaid break taken off (never below 0).
pub fn shift_minutes(start: (u32, u32), finish: (u32, u32), break_min: i64) -> i64 {
    let s = i64::from(start.0) * 60 + i64::from(start.1);
    let mut f = i64::from(finish.0) * 60 + i64::from(finish.1);
    if f < s {
        f += 24 * 60;
    }
    (f - s - break_min.max(0)).max(0)
}

/// Minutes as "8 h 0 min" (a minus when below zero).
pub fn hours_minutes(total: i64) -> String {
    let sign = if total < 0 { "−" } else { "" };
    let a = total.abs();
    format!("{sign}{} h {} min", a / 60, a % 60)
}

/// Minutes in hours, to 2 places ("8.00").
pub fn in_hours(total: i64) -> String {
    let h = total as f64 / 60.0;
    let s = format!("{:.2}", h.abs());
    if total < 0 {
        format!("−{s}")
    } else {
        s
    }
}

/// Power cost.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Power {
    /// kWh a day.
    pub kwh_day: f64,
    /// Cost an hour ($).
    pub hour: f64,
    /// A day.
    pub day: f64,
    /// A week.
    pub week: f64,
    /// A month (a year ÷ 12).
    pub month: f64,
    /// A year (365 days).
    pub year: f64,
}

/// `watts` for `hours` a day at `cents` a kWh.
pub fn power(watts: f64, hours: f64, cents: f64) -> Option<Power> {
    if watts < 0.0 || hours < 0.0 || cents < 0.0 {
        return None;
    }
    let kw = watts / 1000.0;
    let per_kwh = cents / 100.0;
    let day = kw * hours * per_kwh;
    Some(Power {
        kwh_day: tidy(kw * hours),
        hour: tidy(kw * per_kwh),
        day: tidy(day),
        week: tidy(day * 7.0),
        month: tidy(day * 365.0 / 12.0),
        year: tidy(day * 365.0),
    })
}

/// An electric trip: power needed (kWh), cost, each.
pub fn trip_electric(
    distance: f64,
    kwh_per_100: f64,
    cents: f64,
    both: bool,
    people: i32,
) -> Option<(f64, f64, f64)> {
    if distance < 0.0 || kwh_per_100 <= 0.0 || cents < 0.0 {
        return None;
    }
    let d = distance * if both { 2.0 } else { 1.0 };
    let kwh = d * kwh_per_100 / 100.0;
    let cost = kwh * cents / 100.0;
    Some((tidy(kwh), tidy(cost), tidy(cost / f64::from(people.max(1)))))
}

/// Paint: the area to paint (m²) and the litres needed, rounded up to the next 0.1 L.
pub fn paint(
    length: f64,
    width: f64,
    height: f64,
    take_away: f64,
    coats: f64,
    ceiling: bool,
    covers: f64,
) -> Option<(f64, f64)> {
    if length <= 0.0 || width <= 0.0 || height <= 0.0 || covers <= 0.0 || coats <= 0.0 {
        return None;
    }
    let walls = 2.0 * (length + width) * height;
    let area = (walls + if ceiling { length * width } else { 0.0 } - take_away.max(0.0)).max(0.0);
    let litres = (area * coats / covers * 10.0 - 1e-9).ceil() / 10.0;
    Some((tidy(area), tidy(litres)))
}

/// Tiles: the area (m²), tiles needed (rounded up, with extra for cuts) and boxes (when tiles in a box is given).
pub fn tiles(
    length: f64,
    width: f64,
    tile_mm: (f64, f64),
    extra_pct: f64,
    per_box: Option<f64>,
) -> Option<(f64, f64, Option<f64>)> {
    if length <= 0.0 || width <= 0.0 || tile_mm.0 <= 0.0 || tile_mm.1 <= 0.0 {
        return None;
    }
    let area = length * width;
    let tile = tile_mm.0 / 1000.0 * tile_mm.1 / 1000.0;
    let needed = (area / tile * (1.0 + extra_pct.max(0.0) / 100.0) - 1e-9).ceil();
    let boxes = per_box
        .filter(|b| *b > 0.0)
        .map(|b| (needed / b - 1e-9).ceil());
    Some((tidy(area), needed, boxes))
}

/// Concrete: the volume (m³) and bags needed (when one bag makes is given).
pub fn concrete(
    length: f64,
    width: f64,
    depth_mm: f64,
    bag_m3: Option<f64>,
) -> Option<(f64, Option<f64>)> {
    if length <= 0.0 || width <= 0.0 || depth_mm <= 0.0 {
        return None;
    }
    let v = length * width * depth_mm / 1000.0;
    let bags = bag_m3.filter(|b| *b > 0.0).map(|b| (v / b - 1e-9).ceil());
    Some((tidy(v), bags))
}

/// Speed, distance and time: give two (speed in km/h, distance in km, time in hours), get the third.
pub fn speed_distance_time(
    speed: Option<f64>,
    distance: Option<f64>,
    hours: Option<f64>,
) -> Option<(f64, f64, f64)> {
    match (speed, distance, hours) {
        (Some(s), Some(d), None) if s > 0.0 => Some((s, d, d / s)),
        (Some(s), None, Some(h)) => Some((s, tidy(s * h), h)),
        (None, Some(d), Some(h)) if h > 0.0 => Some((tidy(d / h), d, h)),
        _ => None,
    }
}

/// Pace: minutes per km (or mile) at `speed`.
pub fn pace(speed: f64) -> Option<f64> {
    (speed > 0.0).then(|| tidy(60.0 / speed))
}

/// a : b = c : d, with any one of the four missing.
pub fn ratio(a: Option<f64>, b: Option<f64>, c: Option<f64>, d: Option<f64>) -> Option<f64> {
    match (a, b, c, d) {
        (Some(a), Some(b), Some(c), None) if a != 0.0 => Some(tidy(b * c / a)),
        (Some(a), Some(b), None, Some(d)) if b != 0.0 => Some(tidy(a * d / b)),
        (Some(a), None, Some(c), Some(d)) if c != 0.0 => Some(tidy(a * d / c)),
        (None, Some(b), Some(c), Some(d)) if d != 0.0 => Some(tidy(b * c / d)),
        _ => None,
    }
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// An aspect ratio in lowest terms: 1920 × 1080 → (16, 9). Whole numbers only.
pub fn aspect(width: f64, height: f64) -> Option<(u64, u64)> {
    if width <= 0.0
        || height <= 0.0
        || width.fract() != 0.0
        || height.fract() != 0.0
        || width > 1e12
        || height > 1e12
    {
        return None;
    }
    let (w, h) = (width as u64, height as u64);
    let g = gcd(w, h).max(1);
    Some((w / g, h / g))
}

/// Scale `amount` by `by` (1.5, or "150%" as 150 with `percent`).
pub fn scale(amount: f64, by: f64, percent: bool) -> f64 {
    tidy(amount * if percent { by / 100.0 } else { by })
}

/// Numbers typed or pasted for Statistics: separated by spaces, new lines or semicolons, plus commas when the
/// region's decimal mark is a point. Words that aren't numbers are skipped.
pub fn numbers(text: &str, decimal: char) -> Vec<f64> {
    let seps = |c: char| c.is_whitespace() || c == ';' || (decimal == '.' && c == ',');
    text.split(seps)
        .filter(|s| !s.is_empty())
        .filter_map(|s| {
            let s = s.replace('−', "-");
            let s = if decimal == ',' {
                s.replace(',', ".")
            } else {
                s
            };
            s.parse::<f64>().ok().filter(|v| v.is_finite())
        })
        .take(100_000)
        .collect()
}

/// Statistics of some numbers.
#[derive(Debug, Clone, PartialEq)]
pub struct Stats {
    /// How many.
    pub count: usize,
    /// Their sum.
    pub sum: f64,
    /// Mean (average).
    pub mean: f64,
    /// Median.
    pub median: f64,
    /// Mode, or None when no number comes up more than once.
    pub mode: Option<f64>,
    /// Smallest.
    pub min: f64,
    /// Largest.
    pub max: f64,
    /// Range.
    pub range: f64,
    /// Standard deviation (sample), when there are two or more.
    pub sd_sample: Option<f64>,
    /// Standard deviation (population).
    pub sd_population: f64,
}

/// Statistics, or None with no numbers.
pub fn stats(v: &[f64]) -> Option<Stats> {
    if v.is_empty() {
        return None;
    }
    let n = v.len() as f64;
    let sum: f64 = v.iter().sum();
    let mean = sum / n;
    let mut s = v.to_vec();
    s.sort_by(f64::total_cmp);
    let mid = s.len() / 2;
    let median = if s.len() % 2 == 1 {
        s.get(mid).copied().unwrap_or(0.0)
    } else {
        (s.get(mid - 1).copied().unwrap_or(0.0) + s.get(mid).copied().unwrap_or(0.0)) / 2.0
    };
    // mode: the value that comes up most, if more than once and alone
    let mut best: Option<(f64, usize)> = None;
    let mut tie = false;
    let mut i = 0;
    while i < s.len() {
        let x = s.get(i).copied().unwrap_or(0.0);
        let run = s
            .get(i..)
            .unwrap_or(&[])
            .iter()
            .take_while(|y| **y == x)
            .count();
        match best {
            Some((_, c)) if run > c => {
                best = Some((x, run));
                tie = false;
            }
            Some((_, c)) if run == c => tie = true,
            None => best = Some((x, run)),
            _ => {}
        }
        i += run.max(1);
    }
    let mode = best.filter(|(_, c)| *c > 1 && !tie).map(|(x, _)| x);
    let (min, max) = (
        s.first().copied().unwrap_or(0.0),
        s.last().copied().unwrap_or(0.0),
    );
    let sq: f64 = v.iter().map(|x| (x - mean).powi(2)).sum();
    Some(Stats {
        count: v.len(),
        sum: tidy(sum),
        mean: tidy(mean),
        median: tidy(median),
        mode,
        min,
        max,
        range: tidy(max - min),
        sd_sample: (v.len() > 1).then(|| tidy((sq / (n - 1.0)).sqrt())),
        sd_population: tidy((sq / n).sqrt()),
    })
}

/// a x + b = c → x.
pub fn linear(a: f64, b: f64, c: f64) -> Option<f64> {
    (a != 0.0).then(|| tidy((c - b) / a))
}

/// A quadratic's answers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Quadratic {
    /// Two real answers.
    Two(f64, f64),
    /// One answer (they're the same).
    One(f64),
    /// No real answers: real part ± imaginary part i.
    Complex(f64, f64),
    /// a is 0.
    NotQuadratic,
}

/// a x² + b x + c = 0.
pub fn quadratic(a: f64, b: f64, c: f64) -> Quadratic {
    if a == 0.0 {
        return Quadratic::NotQuadratic;
    }
    let d = tidy(b * b - 4.0 * a * c);
    if d > 0.0 {
        let r = d.sqrt();
        Quadratic::Two(tidy((-b + r) / (2.0 * a)), tidy((-b - r) / (2.0 * a)))
    } else if d == 0.0 {
        Quadratic::One(tidy(-b / (2.0 * a)))
    } else {
        Quadratic::Complex(tidy(-b / (2.0 * a)), tidy((-d).sqrt() / (2.0 * a.abs())))
    }
}

/// a₁x + b₁y = c₁ and a₂x + b₂y = c₂ → (x, y); None when the lines are parallel or the same.
pub fn two_unknowns(a1: f64, b1: f64, c1: f64, a2: f64, b2: f64, c2: f64) -> Option<(f64, f64)> {
    let det = a1 * b2 - a2 * b1;
    if det.abs() < 1e-12 {
        return None;
    }
    Some((
        tidy((c1 * b2 - c2 * b1) / det),
        tidy((a1 * c2 - a2 * c1) / det),
    ))
}

/// Cash rounded to 5c the Australian way: 1 or 2c down, 3 or 4c up to 5, 6 or 7c down to 5, 8 or 9c up.
pub fn cash(v: f64) -> f64 {
    let cents = (crate::num::cents(v) * 100.0).round() as i64;
    let r = cents.rem_euclid(5);
    let rounded = if r <= 2 { cents - r } else { cents + (5 - r) };
    rounded as f64 / 100.0
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::float_cmp
)]
mod tests {
    use super::*;
    use crate::num::cents;

    #[test]
    fn the_handovers_examples() {
        // Pay: $32.50 an hour, 38 hours, 5 days
        let p = pay(32.5, "hour", 38.0, 5.0).unwrap();
        assert_eq!(
            (
                cents(p.daily),
                cents(p.weekly),
                cents(p.fortnightly),
                cents(p.monthly),
                cents(p.yearly)
            ),
            (247.0, 1235.0, 2470.0, 5351.67, 64220.0)
        );
        // Electric: 340 km there and back, 16.5 kWh/100 km, 32.5c, 2 people
        let (kwh, cost, each) = trip_electric(340.0, 16.5, 32.5, true, 2).unwrap();
        assert_eq!((kwh, cents(cost), cents(each)), (112.2, 36.47, 18.23));
        // Aspect ratio
        assert_eq!(aspect(1920.0, 1080.0), Some((16, 9)));
        // Cash rounding
        assert_eq!(cash(10.01), 10.0);
        assert_eq!(cash(10.03), 10.05);
        assert_eq!(cash(10.07), 10.05);
        assert_eq!(cash(10.08), 10.1);
    }

    #[test]
    fn time_and_shifts() {
        assert_eq!(shift_minutes((9, 0), (17, 30), 30), 480);
        assert_eq!(shift_minutes((22, 0), (6, 0), 0), 480);
        assert_eq!(hours_minutes(480), "8 h 0 min");
        assert_eq!(hours_minutes(-45), "−0 h 45 min");
        assert_eq!(in_hours(930), "15.50");
    }

    #[test]
    fn home_and_maths() {
        let pw = power(2000.0, 3.0, 30.0).unwrap();
        assert_eq!(
            (pw.kwh_day, cents(pw.day), cents(pw.year)),
            (6.0, 1.8, 657.0)
        );
        let (area, litres) = paint(4.0, 3.0, 2.4, 2.0, 2.0, false, 16.0).unwrap();
        assert_eq!((area, litres), (31.6, 4.0));
        let (a, n, b) = tiles(3.0, 2.0, (300.0, 300.0), 10.0, Some(10.0)).unwrap();
        assert_eq!((a, n, b), (6.0, 74.0, Some(8.0)));
        let (v, bags) = concrete(2.0, 1.0, 100.0, Some(0.01)).unwrap();
        assert_eq!((v, bags), (0.2, Some(20.0)));
        assert_eq!(
            speed_distance_time(Some(100.0), Some(250.0), None).map(|x| x.2),
            Some(2.5)
        );
        assert_eq!(pace(12.0), Some(5.0));
        assert_eq!(ratio(Some(2.0), Some(3.0), Some(4.0), None), Some(6.0));
        assert_eq!(scale(200.0, 150.0, true), 300.0);
        assert_eq!(numbers("1 2;3,4\n5", '.'), vec![1.0, 2.0, 3.0, 4.0, 5.0]);
        assert_eq!(numbers("1,5 2,5", ','), vec![1.5, 2.5]);
        let s = stats(&[2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0]).unwrap();
        assert_eq!(
            (s.mean, s.median, s.mode, s.range, s.sd_population),
            (5.0, 4.5, Some(4.0), 7.0, 2.0)
        );
        assert_eq!(stats(&[1.0, 2.0]).unwrap().mode, None);
        assert_eq!(linear(2.0, 3.0, 11.0), Some(4.0));
        assert_eq!(quadratic(1.0, -3.0, 2.0), Quadratic::Two(2.0, 1.0));
        assert_eq!(quadratic(1.0, 2.0, 1.0), Quadratic::One(-1.0));
        assert_eq!(quadratic(1.0, 2.0, 5.0), Quadratic::Complex(-1.0, 2.0));
        assert_eq!(quadratic(0.0, 2.0, 5.0), Quadratic::NotQuadratic);
        assert_eq!(
            two_unknowns(1.0, 1.0, 10.0, 1.0, -1.0, 2.0),
            Some((6.0, 4.0))
        );
        assert_eq!(two_unknowns(1.0, 1.0, 1.0, 2.0, 2.0, 2.0), None);
    }
}
