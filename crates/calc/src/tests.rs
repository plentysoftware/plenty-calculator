//! 0.20.4's CalcTest.kt, every case, in Rust: the same sums, the same answers.

use crate::paste::{from_text, Pasted, MAX_PASTE};
use crate::show::{format, keys_for, show};
use crate::{evaluate, looks_finished, Num, Why};

/// "12+3" as keys: each character a key, except words in braces: "{sin(}30".
fn keys(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        if c == '{' {
            let w: String = it.by_ref().take_while(|c| *c != '}').collect();
            out.push(w);
        } else {
            out.push(c.to_string());
        }
    }
    out
}

fn calc_with(s: &str, degrees: bool, ans: f64) -> Result<Num, Why> {
    evaluate(&keys(s), degrees, Num::from_f64(ans), || 0.5)
}

fn calc(s: &str) -> f64 {
    calc_with(s, true, 0.0)
        .unwrap_or_else(|w| panic!("{s}: {w:?}"))
        .f64()
}

fn near(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: {a} is not {b}");
}

fn problem(s: &str, why: Why) {
    assert_eq!(calc_with(s, true, 0.0), Err(why), "{s}");
}

fn f(v: f64) -> String {
    format(&Num::from_f64(v), None, true)
}

#[test]
fn basics() {
    assert_eq!(calc("1284×12"), 15408.0);
    assert_eq!(calc("640÷5"), 128.0);
    assert_eq!(calc("1+2×3"), 7.0);
    assert_eq!(calc("(1+2)×3"), 9.0);
    assert_eq!(calc("−3"), -3.0);
    assert_eq!(calc("2−−3"), 5.0);
    assert_eq!(calc("0.1+0.2"), 0.3);
    assert_eq!(calc(".5"), 0.5);
}

#[test]
fn brackets_close_themselves() {
    assert_eq!(calc("(1+2×(1+0"), 3.0);
    assert_eq!(calc("(1+2"), 3.0);
}

#[test]
fn side_by_side_multiplies() {
    near(calc("2{π}"), std::f64::consts::PI * 2.0, 1e-12, "2π");
    assert_eq!(calc("3(4)"), 12.0);
    assert_eq!(calc("(1+2)(3+4)"), 21.0);
    near(calc("2{sin(}30)"), 1.0, 1e-12, "2 sin 30");
}

#[test]
fn percentages() {
    assert_eq!(calc("10%"), 0.1);
    near(calc("200+10%"), 220.0, 1e-9, "200+10%");
    near(calc("200−10%"), 180.0, 1e-9, "200−10%");
    near(calc("200×10%"), 20.0, 1e-9, "200×10%");
    near(calc("15%×64"), 9.6, 1e-9, "15%×64");
}

#[test]
fn scientific() {
    assert_eq!(calc("{sin(}30)"), 0.5);
    assert_eq!(calc("{sin(}180)"), 0.0);
    assert_eq!(calc("{sin(}30)+{√(}16)"), 4.5);
    near(calc("{sin⁻¹(}0.5)"), 30.0, 1e-9, "asin");
    near(
        calc_with("{sin(}{π}÷2)", false, 0.0).unwrap().f64(),
        1.0,
        1e-12,
        "sin π/2",
    );
    assert_eq!(calc("{log(}100)"), 2.0);
    near(calc("{ln(}{e})"), 1.0, 1e-12, "ln e");
    assert_eq!(calc("2^10"), 1024.0);
    assert_eq!(calc("2^3^2"), 512.0);
    assert_eq!(calc("5{²}"), 25.0);
    assert_eq!(calc("4{⁻¹}"), 0.25);
    assert_eq!(calc("5!"), 120.0);
    assert_eq!(calc("{abs(}−7)"), 7.0);
    assert_eq!(calc("10^3"), 1000.0);
    assert_eq!(calc("1.5E20"), 1.5e20);
    near(calc("2.5E−3"), 2.5e-3, 1e-18, "2.5E−3");
    assert_eq!(calc_with("{Ans}", true, 42.0).unwrap().f64(), 42.0);
    assert_eq!(calc("2{Rand}"), 1.0);
}

#[test]
fn problems() {
    problem("1÷0", Why::DivideByZero);
    problem("{√(}−4)", Why::NotANumber);
    problem("{ln(}0)", Why::NotANumber);
    problem("{tan(}90)", Why::NotANumber);
    problem("2.5!", Why::NotANumber);
    problem("1+", Why::Incomplete);
    problem("×2", Why::Incomplete);
    problem("200!", Why::TooBig);
}

#[test]
fn showing_numbers() {
    assert_eq!(f(15408.0), "15,408");
    assert_eq!(format(&Num::from_f64(15408.0), None, false), "15408");
    assert_eq!(f(-1234.5), "−1,234.5");
    assert_eq!(f(1.0 / 3.0), "0.3333333333");
    assert_eq!(format(&Num::from_f64(10.0 / 3.0), Some(2), true), "3.33");
    assert_eq!(f(1.5e20), "1.5E20");
    assert_eq!(f(2.5e-12), "2.5E−12");
    assert_eq!(f(0.0), "0");
}

#[test]
fn showing_keys() {
    assert_eq!(show(&keys("1284×12"), true), "1,284 × 12");
    assert_eq!(show(&keys("{sin(}30)+{√(}16)"), true), "sin(30) + √(16)");
    assert_eq!(show(&keys("−3×−2"), true), "−3 × −2");
}

#[test]
fn answer_as_keys() {
    assert_eq!(
        keys_for(&Num::from_f64(-12.5)),
        vec!["−", "1", "2", ".", "5"]
    );
    assert_eq!(
        evaluate(&keys_for(&Num::from_f64(-12.5)), true, Num::ZERO, || 0.0)
            .unwrap()
            .f64(),
        -12.5
    );
}

#[test]
fn finished() {
    assert!(looks_finished(&keys("1+2")));
    assert!(!looks_finished(&keys("1+")));
    assert!(!looks_finished(&keys("12")));
    assert!(looks_finished(&keys("{sin(}30")));
}

#[test]
fn no_floating_point_noise() {
    assert_eq!(calc("1−0.9−0.1"), 0.0);
    assert_eq!(calc("0.1+0.2−0.3"), 0.0);
    assert_eq!(calc("100−99.99"), 0.01);
    assert_eq!(calc("1.1+2.2"), 3.3);
    assert_eq!(calc("1.1×1.1"), 1.21);
}

#[test]
fn fifteen_digits_kept() {
    assert_eq!(calc("123456789012345+0"), 123_456_789_012_345.0);
    assert_eq!(
        format(
            &calc_with("123456789012345", true, 0.0).unwrap(),
            None,
            true
        ),
        "123,456,789,012,345"
    );
    assert_eq!(
        format(
            &calc_with("999999999999999+0", true, 0.0).unwrap(),
            None,
            true
        ),
        "999,999,999,999,999"
    );
    assert_eq!(
        format(
            &calc_with("999999999999998+1", true, 0.0).unwrap(),
            None,
            true
        ),
        "999,999,999,999,999"
    );
}

#[test]
fn biggest_and_smallest() {
    problem("10^400", Why::TooBig);
    problem("0^−1", Why::DivideByZero);
    // rounding the biggest double up would go past it
    problem("1.7976931348623157E308×1", Why::TooBig);
    assert_eq!(calc("10^−400"), 0.0);
    assert_eq!(f(1e-10), "1E−10");
    assert_eq!(format(&Num::Float(f64::INFINITY), None, true), "∞");
    assert_eq!(format(&Num::Float(f64::NAN), None, true), "0");
}

#[test]
fn rounding_the_way_people_do() {
    assert_eq!(format(&Num::from_f64(2.5), Some(0), true), "3");
    assert_eq!(format(&Num::from_f64(-2.5), Some(0), true), "−3");
    assert_eq!(format(&Num::from_f64(1.005), Some(2), true), "1.01");
    assert_eq!(format(&Num::from_f64(2.0 / 3.0), Some(2), true), "0.67");
    assert_eq!(format(&Num::from_f64(2.0), Some(2), true), "2.00");
}

#[test]
fn answers_used_again_keep_their_shortest_form() {
    assert_eq!(
        keys_for(&calc_with("0.1+0.2", true, 0.0).unwrap()),
        vec!["0", ".", "3"]
    );
    assert_eq!(keys_for(&Num::from_f64(1e20)), vec!["1", "E", "2", "0"]);
    assert_eq!(
        keys_for(&Num::from_f64(1.234567890123e20)).join(""),
        "1.234567890123E20"
    );
    assert_eq!(keys_for(&Num::from_f64(-2.5e-12)).join(""), "−2.5E−12");
    assert_eq!(keys_for(&Num::from_f64(1e-9)).join(""), "0.000000001");
    assert_eq!(keys_for(&Num::ZERO), vec!["0"]);
    for v in [
        0.3,
        1.0 / 3.0,
        -7.0,
        1e15,
        1.234567890123e20,
        -2.5e-12,
        123_456_789_012_345.0,
        4.9e-324,
        1e300,
    ] {
        let tidy = Num::Float(v).tidy().unwrap().f64();
        let back = evaluate(&keys_for(&Num::from_f64(v)), true, Num::ZERO, || 0.0)
            .unwrap()
            .f64();
        assert_eq!(back, tidy, "{v}");
        assert!(keys_for(&Num::from_f64(v)).len() <= 25, "{v}");
    }
}

fn pasted(s: &str) -> String {
    match from_text(Some(s)) {
        Pasted::Keys(k) => k.join(""),
        Pasted::TooLong => "too long".into(),
        Pasted::NotASum => "not a sum".into(),
    }
}

#[test]
fn pasting() {
    assert_eq!(pasted("$1,284.50"), "1284.50");
    assert_eq!(pasted(" \u{A0}1 284.50\n"), "1284.50");
    assert_eq!(pasted("-12"), "−12");
    assert_eq!(pasted("–12"), "−12");
    assert_eq!(pasted("1.5e-3"), "1.5E−3");
    assert_eq!(pasted("1.5E+3"), "1.5E3");
    assert_eq!(pasted("(2+3)*4"), "(2+3)×4");
    assert_eq!(pasted("2/4"), "2÷4");
    assert_eq!(pasted("200 + 10%"), "200+10%");
    assert_eq!(pasted("= 42 ="), "42");
    assert_eq!(pasted("1,5"), "1.5");
    assert_eq!(pasted("√9+1"), "√(9)+1");
    assert_eq!(pasted("sqrt(16)"), "√(16)");
    assert_eq!(pasted("asin(0.5)"), "sin⁻¹(0.5)");
    assert_eq!(pasted("PI*2"), "π×2");
    assert_eq!(pasted("1x2"), "1×2");
    // hidden characters (right-to-left marks, zero-width spaces) are left out
    assert_eq!(pasted("\u{202E}1\u{200B}23"), "123");
    let Pasted::Keys(k) = from_text(Some("200 + 10%")) else {
        panic!("200 + 10%")
    };
    near(
        evaluate(&k, true, Num::ZERO, || 0.0).unwrap().f64(),
        220.0,
        1e-9,
        "pasted 200 + 10%",
    );
}

#[test]
fn pasting_odd_text() {
    for s in [
        "",
        "   ",
        "hello",
        "x",
        "1,2,3",
        "1.2.3",
        "😀",
        "12 apples",
        "call 0400 000 000?",
        "<script>",
        "1;2",
        "\u{0}",
        "%",
        "()",
    ] {
        assert_eq!(pasted(s), "not a sum", "{s:?}");
    }
    assert_eq!(pasted(&"1".repeat(MAX_PASTE + 1)), "too long");
    assert_eq!(pasted(&"1+".repeat(200)), "too long");
    assert_eq!(from_text(None), Pasted::NotASum);
    problem("1÷0", Why::DivideByZero);
    let k = match from_text(Some("((((")) {
        Pasted::Keys(k) => k,
        _ => vec!["(".to_string()],
    };
    assert!(evaluate(&k, true, Num::ZERO, || 0.0).is_err());
}

#[test]
fn the_handovers_rules() {
    // handover §8
    assert_eq!(
        format(&calc_with("0.1+0.2", true, 0.0).unwrap(), None, true),
        "0.3"
    );
    assert_eq!(calc("1−0.9−0.1"), 0.0);
    assert_eq!(calc("200+10%"), 220.0);
    assert_eq!(format(&Num::from_f64(2.345), Some(2), true), "2.35");
    // nothing 0.20.4 could do is lost: 170! is about 7.257E306
    assert_eq!(
        format(&calc_with("170!", true, 0.0).unwrap(), None, true),
        "7.257415615E306"
    );
    // and exact decimals go further than a double: 0.1 × 3 is exactly 0.3
    assert_eq!(
        keys_for(&calc_with("0.1×3", true, 0.0).unwrap()).join(""),
        "0.3"
    );
}

#[test]
fn never_crashes() {
    for s in [
        "((((((((((",
        "))))",
        "×÷",
        "^^",
        "E",
        "1E",
        "1E−",
        "{sin(}",
        "√",
        "..",
        "1..2",
        "%%%",
        "!!",
        "−−−−",
        "{Ans}{Ans}",
        "9^9^9^9",
    ] {
        let _ = calc_with(s, true, 0.0);
    }
    let deep: String = "(".repeat(300);
    let _ = calc_with(&deep, true, 0.0);
}

#[test]
fn tiny_numbers_keep_their_digits() {
    // a decimal's 28 places can't hold 15 digits of 3.3 × 10⁻²¹: it's worked out in floating point instead
    assert_eq!(
        format(
            &calc_with("1÷300000000000000000000", true, 0.0).unwrap(),
            None,
            true
        ),
        "3.333333333E−21"
    );
    assert_eq!(
        format(
            &calc_with("1.602176634E−19×7.25", true, 0.0).unwrap(),
            None,
            true
        ),
        "1.16157806E−18"
    );
    assert_eq!(
        format(
            &calc_with("0.0000001×0.0000001", true, 0.0).unwrap(),
            None,
            true
        ),
        "1E−14"
    );
}
