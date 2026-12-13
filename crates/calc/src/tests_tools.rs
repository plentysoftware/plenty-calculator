//! 0.20.4's ToolsTest.kt (the tools, fractions, rates) and CalcFormatTest.kt (region marks), in Rust.

use jiff::civil::date;

use crate::num::{cents, tidy};
use crate::paste::{from_text, Pasted};
use crate::region::Marks;
use crate::tools::*;
use crate::{evaluate, Num};

fn near(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: {a} is not {b}");
}

#[test]
fn gsts() {
    let add = gst(100.0, 10.0, false);
    assert_eq!(add.gst, 10.0);
    assert_eq!(add.including, 110.0);
    let inc = gst(110.0, 10.0, true);
    near(inc.excluding, 100.0, 1e-9, "ex");
    near(inc.gst, 10.0, 1e-9, "gst");
    near(gst(115.0, 15.0, true).gst, 15.0, 1e-9, "15%");
    assert_eq!(gst(50.0, 0.0, false).gst, 0.0);
}

#[test]
fn percents() {
    assert_eq!(percent_of(15.0, 80.0), 12.0);
    assert_eq!(what_percent(12.0, 80.0), 15.0);
    assert!(what_percent(1.0, 0.0).is_nan());
    assert_eq!(change(80.0, 100.0), 25.0);
    assert_eq!(change(100.0, 80.0), -20.0);
    assert_eq!(change(-100.0, -50.0), 50.0);
    let d = discount(79.95, 30.0);
    near(d.pay, 55.965, 1e-9, "pay");
    near(d.save, 23.985, 1e-9, "save");
    assert_eq!(cents(d.pay), 55.97);
    assert_eq!(cents(0.125), 0.13);
}

#[test]
fn tip_and_split() {
    let s = split(100.0, 10.0, 3, false);
    assert_eq!(s.tip, 10.0);
    assert_eq!(s.total, 110.0);
    near(s.each, 36.666_666_666_666_7, 1e-9, "each");
    let r = split(100.0, 10.0, 3, true);
    assert_eq!(r.each, 37.0);
    assert_eq!(r.total, 111.0);
    near(r.tip, 11.0, 1e-9, "tip");
    assert_eq!(split(60.0, 0.0, 2, true).each, 30.0);
    assert_eq!(split(50.0, 0.0, 0, false).each, 50.0);
}

#[test]
fn dates() {
    let b = between(date(2026, 12, 5), date(2027, 3, 1), false).unwrap();
    assert_eq!(
        (b.days, b.weeks, b.week_days, b.months, b.period_days),
        (86, 12, 2, 2, 24)
    );
    let week = between(date(2026, 12, 7), date(2026, 12, 11), true).unwrap();
    assert_eq!((week.days, week.working_days), (5, 5));
    assert_eq!(
        between(date(2027, 3, 1), date(2026, 12, 5), false)
            .unwrap()
            .days,
        86
    );
    assert_eq!(
        between(date(2026, 12, 5), date(2026, 12, 19), false)
            .unwrap()
            .working_days,
        10
    );
    assert_eq!(
        add(date(2026, 12, 5), 0, 2, 3, 3, false),
        Some(date(2027, 3, 1))
    );
    assert_eq!(
        add(date(2026, 3, 31), 0, 1, 0, 0, true),
        Some(date(2026, 2, 28))
    );
}

#[test]
fn loans() {
    let l = loan(500_000.0, 6.0, 30.0, 12).unwrap();
    assert_eq!(cents(l.repayment), 2997.75);
    assert_eq!(l.count, 360);
    near(cents(l.interest), 579_190.95, 0.05, "interest");
    let free = loan(1200.0, 0.0, 1.0, 12).unwrap();
    assert_eq!(free.repayment, 100.0);
    assert_eq!(free.interest, 0.0);
    assert!(loan(0.0, 5.0, 1.0, 12).is_none());
    assert!(loan(100.0, 5.0, 0.0, 12).is_none());
    let s = savings(1000.0, 100.0, 5.0, 10.0, 12).unwrap();
    near(cents(s.balance), 17175.24, 0.05, "balance");
    assert_eq!(s.deposited, 13000.0);
    assert_eq!(savings(0.0, 100.0, 0.0, 2.0, 12).unwrap().balance, 2400.0);
}

#[test]
fn unit_prices() {
    let a = per_base(4.50, 500.0, Measure::G).unwrap();
    let b = per_base(8.00, 1.0, Measure::Kg).unwrap();
    near(per_shown(a, Measure::G, false), 0.9, 1e-12, "per 100 g");
    near(per_shown(b, Measure::Kg, true), 8.0, 1e-12, "per kg");
    assert_eq!(cheapest(&[(Some(a), 0), (Some(b), 0)]), Some(1));
    assert_eq!(cheapest(&[(Some(a), 0), (Some(0.001), 1)]), None);
    assert!(per_base(3.0, 0.0, Measure::G).is_none());
    assert_eq!(cheapest(&[(Some(a), 0), (None, 0)]), None);
}

#[test]
fn trips() {
    let t = trip(350.0, 8.5, 1.899, true, 2, true).unwrap();
    near(t.fuel, 59.5, 1e-9, "fuel");
    near(t.cost, 112.9905, 1e-9, "cost");
    near(t.each, 56.495_25, 1e-9, "each");
    let us = trip(300.0, 30.0, 3.5, false, 1, false).unwrap();
    near(us.fuel, 10.0, 1e-12, "us fuel");
    near(us.cost, 35.0, 1e-12, "us cost");
    assert!(trip(100.0, 0.0, 2.0, false, 1, true).is_none());
}

#[test]
fn bases() {
    assert_eq!(parse_base("1111 1111", 2), Some(255));
    assert_eq!(parse_base("ff", 16), Some(255));
    assert_eq!(parse_base("0xFF", 16), Some(255));
    assert_eq!(parse_base("10", 8), Some(8));
    assert_eq!(parse_base("12", 2), None);
    assert_eq!(parse_base("", 10), None);
    assert_eq!(parse_base("99999999999999999999", 10), None);
    assert_eq!(show_base(255, 2), "1111 1111");
    assert_eq!(show_base(255, 16), "FF");
    assert_eq!(show_base(16, 2), "1 0000");
    assert_eq!(show_base(1_000_000, 10), "1,000,000");
    assert_eq!(show_base(-10, 16), "-A");
}

#[test]
fn fractions() {
    let f = |v: f64, mixed: bool| fraction(v, 10_000).map(|x| show_fraction(&x, mixed, true));
    assert_eq!(f(0.75, true).as_deref(), Some("3/4"));
    assert_eq!(f(1.5, true).as_deref(), Some("1 1/2"));
    assert_eq!(f(1.5, false).as_deref(), Some("3/2"));
    assert_eq!(f(tidy(1.0 / 3.0), true).as_deref(), Some("1/3"));
    assert_eq!(f(tidy(-16.0 / 7.0), true).as_deref(), Some("−2 2/7"));
    assert_eq!(f(1234.125, true).as_deref(), Some("1,234 1/8"));
    assert_eq!(f(2.0, true), None);
    assert_eq!(f(std::f64::consts::PI, true), None);
    assert_eq!(f(0.123_456_789, true), None);
}

#[test]
fn currency_rates() {
    let json = r#"[{"date":"2026-12-04","base":"EUR","quote":"EUR","rate":1.0},
        {"date":"2026-12-05","base":"EUR","quote":"AUD","rate":1.6512},
        {"date":"2026-12-05","base":"EUR","quote":"USD","rate":1.0834},
        {"date":"2026-12-05","base":"EUR","quote":"XAU","rate":0.0004},
        {"date":"2026-12-05","base":"EUR","quote":"BAD","rate":-1},
        {"date":"2026-12-05","base":"USD","quote":"JPY","rate":150},
        {"date":"2026-12-05","base":"EUR","quote":"lower","rate":2}]"#;
    let p = rates::parse(json).unwrap();
    assert_eq!(
        p.rates.keys().cloned().collect::<Vec<_>>(),
        vec!["AUD", "EUR", "USD"]
    );
    assert_eq!(p.rates.get("AUD"), Some(&1.6512));
    assert_eq!(p.date, "2026-12-05");
    assert!(rates::parse(r#"{"status":422,"message":"invalid currency"}"#).is_none());
    assert!(rates::parse("not json").is_none());
    assert!(rates::parse("[]").is_none());
    assert!(rates::URL.starts_with("https://"));
}

#[test]
fn australia_is_as_written() {
    let m = Marks::default();
    assert_eq!(m.shown("1,284.5"), "1,284.5");
    assert_eq!(m.to_plain("1,284.5"), "1,284.5");
    assert_eq!(m.number("1,284.5"), Some(1284.5));
}

#[test]
fn germany() {
    let m = Marks::clean(',', '.');
    assert_eq!(m.shown("1,284.5"), "1.284,5");
    assert_eq!(m.shown("12 × 3.5"), "12 × 3,5");
    assert_eq!(
        m.shown(&crate::show::format(
            &Num::from_f64(1_234_567.25),
            None,
            true
        )),
        "1.234.567,25"
    );
    assert_eq!(m.to_plain("1.284,5"), "1284.5");
    assert_eq!(m.to_plain("12.500.000"), "12500000");
    assert_eq!(m.to_plain("1.5"), "1.5");
    assert_eq!(m.to_plain("0.125"), "0.125");
    assert_eq!(m.to_plain("3.14159"), "3.14159");
    assert_eq!(m.number("1.284,5"), Some(1284.5));
    assert_eq!(m.number("2,5"), Some(2.5));
    assert_eq!(m.number("1.5"), Some(1.5));
    let Pasted::Keys(k) = from_text(Some(&m.to_plain("1.284,50 + 2,5"))) else {
        panic!("pasted")
    };
    near(
        evaluate(&k, true, Num::ZERO, || 0.0).unwrap().f64(),
        1287.0,
        1e-9,
        "pasted",
    );
}

#[test]
fn france_switzerland_and_odd_marks() {
    let m = Marks::clean(',', ' ');
    assert_eq!(m.shown("1,284.5"), "1 284,5");
    assert_eq!(m.to_plain("1 284,5"), "1284.5");
    let m = Marks::clean('.', '’');
    assert_eq!(m.shown("1,284.5"), "1’284.5");
    assert_eq!(m.to_plain("1’284.5"), "1284.5");
    assert_eq!(
        Marks::clean('x', 'y'),
        Marks {
            decimal: '.',
            group: ','
        }
    );
    assert_eq!(
        Marks::clean(',', ','),
        Marks {
            decimal: ',',
            group: '.'
        }
    );
    assert_eq!(
        Marks::clean(',', '\u{202F}'),
        Marks {
            decimal: ',',
            group: '\u{202F}'
        }
    );
    assert_eq!(
        Marks::clean('\u{066B}', '\u{066C}'),
        Marks {
            decimal: '.',
            group: ','
        }
    );
    assert_eq!(
        Marks::clean('.', '.'),
        Marks {
            decimal: '.',
            group: ','
        }
    );
}

fn conv(v: f64, g: &str, from: &str, to: &str) -> f64 {
    let g = crate::units::group(g).unwrap();
    crate::units::convert(v, g.unit(from).unwrap(), g.unit(to).unwrap())
}

#[test]
fn every_group_is_sound() {
    let gs = crate::units::groups();
    for g in &gs {
        assert!(g.unit(&g.from).is_some(), "{} from", g.id);
        assert!(g.unit(&g.to).is_some(), "{} to", g.id);
        let mut ids: Vec<&str> = g.units.iter().map(|u| u.id.as_str()).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), g.units.len(), "{} ids unique", g.id);
        for u in &g.units {
            for w in &g.units {
                let there = crate::units::convert(7.25, u, w);
                near(
                    crate::units::convert(there, w, u),
                    7.25,
                    1e-9,
                    &format!("{} {}->{}", g.id, u.id, w.id),
                );
            }
        }
    }
    assert_eq!(gs.len(), 17);
}

#[test]
fn conversions() {
    assert_eq!(conv(1.0, "length", "in", "cm"), 2.54);
    assert_eq!(conv(1.0, "length", "mi", "km"), 1.609344);
    assert_eq!(conv(71.0, "length", "in", "cm"), 180.34);
    near(
        conv(1.0, "length", "m", "ft"),
        3.280_839_895_013_12,
        1e-12,
        "m ft",
    );
    near(
        conv(1.0, "weight", "kg", "lb"),
        2.204_622_621_848_78,
        1e-12,
        "kg lb",
    );
    near(conv(1.0, "weight", "st", "lb"), 14.0, 1e-12, "st lb");
    near(conv(1.0, "weight", "lb", "oz"), 16.0, 1e-12, "lb oz");
    near(conv(100.0, "temperature", "c", "f"), 212.0, 1e-9, "c f");
    near(conv(-40.0, "temperature", "f", "c"), -40.0, 1e-9, "f c");
    near(conv(-273.15, "temperature", "c", "k"), 0.0, 1e-9, "c k");
    near(conv(98.6, "temperature", "f", "c"), 37.0, 1e-9, "body");
    near(conv(1.0, "volume", "cup", "tbsp"), 12.5, 1e-12, "cup tbsp");
    near(
        conv(1.0, "volume", "gal_us", "l"),
        3.785_411_784,
        1e-12,
        "gal l",
    );
    assert_eq!(conv(1.0, "area", "ha", "m2"), 10000.0);
    near(
        conv(3.0, "area", "square", "m2"),
        27.870_912,
        1e-9,
        "squares",
    );
    near(
        conv(1.0, "area", "ha", "acre"),
        2.471_053_814_671_65,
        1e-12,
        "ha acre",
    );
    near(
        conv(27.777_777_777_777_8, "speed", "mps", "kmh"),
        100.0,
        1e-9,
        "mps kmh",
    );
    near(
        conv(100.0, "speed", "kmh", "mph"),
        62.137_119_223_733_4,
        1e-9,
        "kmh mph",
    );
    assert_eq!(conv(1.5, "time", "h", "min"), 90.0);
    assert_eq!(conv(1.0, "data", "mib", "kib"), 1024.0);
    near(
        conv(1.0, "data", "tb", "gib"),
        931.322_574_615_479,
        1e-9,
        "tb gib",
    );
    near(
        conv(100.0, "dataspeed", "mbps", "MBps"),
        12.5,
        1e-12,
        "mbps",
    );
    near(
        conv(10.0, "fuel", "l100", "mpg_us"),
        23.521_458_333_333_3,
        1e-9,
        "mpg",
    );
    near(conv(10.0, "fuel", "l100", "kml"), 10.0, 1e-12, "kml");
    near(
        conv(23.521_458_333_333_3, "fuel", "mpg_us", "l100"),
        10.0,
        1e-9,
        "back",
    );
    assert!(conv(0.0, "fuel", "kml", "l100").is_nan());
    near(
        conv(100.0, "power", "kw", "hp"),
        134.102_208_959_503,
        1e-9,
        "hp",
    );
    near(conv(4.184, "energy", "kj", "kcal"), 1.0, 1e-12, "kcal");
    near(conv(1.0, "energy", "kwh", "mj"), 3.6, 1e-12, "kwh");
    near(
        conv(1.0, "pressure", "atm", "psi"),
        14.695_948_775_514_2,
        1e-9,
        "psi",
    );
    near(conv(220.0, "pressure", "kpa", "psi"), 32.0, 0.1, "tyres");
    near(
        conv(180.0, "angle", "deg", "rad"),
        std::f64::consts::PI,
        1e-12,
        "rad",
    );
    near(conv(1.0, "force", "kgf", "n"), 9.80665, 1e-12, "kgf");
    near(
        conv(100.0, "torque", "nm", "lbft"),
        73.756_214_927_727,
        1e-9,
        "lbft",
    );
    near(conv(3000.0, "frequency", "rpm", "hz"), 50.0, 1e-12, "rpm");
}

#[test]
fn currency() {
    let rates: std::collections::BTreeMap<String, f64> =
        [("EUR", 1.0), ("AUD", 1.65), ("USD", 1.1)]
            .iter()
            .map(|(k, v)| ((*k).to_string(), *v))
            .collect();
    let g = crate::units::currency(&rates, str::to_string, "AUD", "USD");
    near(
        crate::units::convert(165.0, g.unit("AUD").unwrap(), g.unit("USD").unwrap()),
        110.0,
        1e-9,
        "aud usd",
    );
    assert_eq!(
        g.units.iter().map(|u| u.id.as_str()).collect::<Vec<_>>(),
        vec!["AUD", "EUR", "USD"]
    );
}
