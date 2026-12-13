//! The tools as cards (docs/REWRITE.md, "How the tools are being built"): 0.20.4's layout, words and field keys
//! (`ToolScreens.kt`), the sums from `calc::tools`. One Slint screen draws every tool.

use calc::num::cents;
use calc::Num;

use crate::words::{fill, w};
use crate::{AnswerRowData, State, ToolBox, ToolCardData, ToolChip, ToolDate, ToolStep};
use slint::{ModelRc, SharedString, VecModel};

/// The tools built so far (the rest show "still being rebuilt").
pub const BUILT: [&str; 16] = [
    "gst",
    "percent",
    "split",
    "loan",
    "fuel",
    "bases",
    "dates",
    "unit_price",
    "pay",
    "time",
    "power",
    "paint",
    "speed",
    "ratio",
    "stats",
    "equations",
];

/// Unit price compares this many items at most (0.20.4).
const MAX_ITEMS: usize = 6;

pub(crate) fn field(st: &State, key: &str, default: &str) -> String {
    st.saved
        .own
        .fields
        .get(key)
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

/// A box's number: plain ("1,284.50") or a sum ("100/3"), as the calculator would work it out; None when empty.
pub(crate) fn num(st: &State, key: &str, default: &str) -> Option<f64> {
    let text = field(st, key, default);
    let plain = st.marks().to_plain(text.trim());
    if plain.is_empty() {
        return None;
    }
    match calc::paste::from_text(Some(&plain)) {
        calc::paste::Pasted::Keys(k) => calc::evaluate(&k, true, Num::ZERO, || 0.0)
            .ok()
            .map(Num::f64),
        _ => None,
    }
}

pub(crate) fn shown(st: &State, v: Option<f64>) -> String {
    match v {
        Some(v) if v.is_finite() => st.marks().shown(&calc::show::format(
            &Num::from_f64(v),
            st.saved.settings.places_or_none(),
            st.saved.settings.grouping,
        )),
        _ => "—".into(),
    }
}

fn pct(st: &State, v: Option<f64>) -> String {
    match v {
        Some(v) if v.is_finite() => format!(
            "{}%",
            st.marks()
                .shown(&calc::show::format(
                    &Num::from_f64(v),
                    Some(st.saved.settings.places_or_none().unwrap_or(2)),
                    st.saved.settings.grouping
                ))
                .trim_end_matches('0')
                .trim_end_matches(['.', ','])
        ),
        _ => "—".into(),
    }
}

/// Money: two places with Format's currency sign (0.20.4's `CalcUi.money`).
pub fn money(st: &State, v: Option<f64>) -> String {
    let Some(v) = v.filter(|v| v.is_finite()) else {
        return "—".into();
    };
    let c = cents(v);
    let sign = plenty_ui::region::currency_sign(
        &plenty_ui::region::Region::new(st.saved.shared.region.clone(), "AU", None, None)
            .currency(),
    );
    format!(
        "{}{sign}{}",
        if c < 0.0 { "−" } else { "" },
        st.marks().shown(&calc::show::format(
            &Num::from_f64(c.abs()),
            Some(2),
            st.saved.settings.grouping
        ))
    )
}

pub(crate) fn tbox(st: &State, label: &str, key: &str, default: &str) -> ToolBox {
    ToolBox {
        label: label.into(),
        key: key.into(),
        text: field(st, key, default).into(),
    }
}

pub(crate) fn chips(
    st: &State,
    key: &str,
    options: &[(&str, String)],
    default: &str,
) -> Vec<ToolChip> {
    let now = field(st, key, default);
    let now = if options.iter().any(|(v, _)| *v == now) {
        now
    } else {
        default.to_string()
    };
    options
        .iter()
        .map(|(v, l)| ToolChip {
            key: key.into(),
            value: (*v).into(),
            label: l.clone().into(),
            on: *v == now,
        })
        .collect()
}

pub(crate) fn step(
    st: &State,
    label: &str,
    key: &str,
    min: i32,
    max: i32,
    default: i32,
) -> (ToolStep, i32) {
    let v = field(st, key, &default.to_string())
        .parse::<i32>()
        .unwrap_or(default)
        .clamp(min, max);
    (
        ToolStep {
            label: label.into(),
            key: key.into(),
            value: v,
        },
        v,
    )
}

pub(crate) fn model<T: Clone + 'static>(v: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(v))
}

pub(crate) fn answer(label: &str, value: String, main: bool) -> AnswerRowData {
    AnswerRowData {
        label: label.into(),
        value: value.into(),
        main,
    }
}

pub(crate) fn card(
    heading: &str,
    boxes: Vec<ToolBox>,
    chips: Vec<ToolChip>,
    steps: Vec<ToolStep>,
    answers: Vec<AnswerRowData>,
    note: &str,
) -> ToolCardData {
    ToolCardData {
        heading: heading.into(),
        dates: model(vec![]),
        boxes: model(boxes),
        chips: model(chips),
        steps: model(steps),
        answers: model(answers),
        note: note.into(),
    }
}

/// Today on this phone.
pub fn today(st: &State) -> jiff::civil::Date {
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
        + st.offset;
    jiff::Timestamp::from_millisecond(ms)
        .map(|t| t.to_zoned(jiff::tz::TimeZone::UTC).date())
        .unwrap_or(jiff::civil::date(2026, 1, 1))
}

/// A date field (0.20.4 keeps them as "2026-12-05"), or today.
fn date_field(st: &State, key: &str) -> jiff::civil::Date {
    field(st, key, "")
        .parse::<jiff::civil::Date>()
        .unwrap_or_else(|_| today(st))
}

/// A date field as the picker opens on it.
pub fn date_of(st: &State, key: &str) -> (i32, u32, u32) {
    let d = date_field(st, key);
    (i32::from(d.year()), d.month() as u32, d.day() as u32)
}

/// A date as Settings, Format writes dates.
fn date_text(st: &State, d: jiff::civil::Date) -> String {
    let fmt = plenty_ui::region::Region::new(st.saved.shared.region.clone(), "AU", None, None)
        .date_format();
    plenty_ui::settings::show_date(
        &fmt,
        (i32::from(d.year()), d.month() as u32, d.day() as u32),
    )
}

fn day_name(d: jiff::civil::Date) -> String {
    use jiff::civil::Weekday::*;
    match d.weekday() {
        Monday => "Monday",
        Tuesday => "Tuesday",
        Wednesday => "Wednesday",
        Thursday => "Thursday",
        Friday => "Friday",
        Saturday => "Saturday",
        Sunday => "Sunday",
    }
    .into()
}

fn tdate(st: &State, label: &str, key: &str) -> ToolDate {
    ToolDate {
        label: label.into(),
        key: key.into(),
        text: date_text(st, date_field(st, key)).into(),
    }
}

/// The steppers' limits, by field key.
pub fn step_limits(key: &str) -> (i32, i32, i32) {
    match key {
        "split_people" => (1, 99, 2),
        "fuel_people" => (1, 99, 1),
        _ => (1, 99, 1),
    }
}

/// The cards for `mode`: the new tools and Trip cost's Electric kind first, then 0.20.4's tools, then the extras
/// (Trip cost's kind chips, Round cash to 5c's totals).
pub fn cards(st: &State, mode: &str) -> Vec<ToolCardData> {
    if let Some(c) = crate::new_tools_ui::cards(st, mode) {
        return c;
    }
    let mut c = old_cards(st, mode);
    crate::new_tools_ui::extra(st, mode, &mut c);
    c
}

fn old_cards(st: &State, mode: &str) -> Vec<ToolCardData> {
    let results = w("calc_results");
    match mode {
        "gst" => {
            let rate = st.saved.settings.gst_rate;
            let rate_text = format!(
                "{}%",
                st.marks()
                    .shown(&calc::show::format(&Num::from_f64(rate), None, false))
            );
            let how = chips(
                st,
                "gst_how",
                &[
                    ("add", fill("calc_gst_add", &[&rate_text])),
                    ("out", w("calc_gst_out")),
                ],
                "add",
            );
            let includes = field(st, "gst_how", "add") == "out";
            let g = num(st, "gst_amount", "").map(|a| calc::tools::gst(a, rate, includes));
            vec![
                card(
                    "",
                    vec![tbox(st, &w("calc_amount"), "gst_amount", "")],
                    how,
                    vec![],
                    vec![],
                    "",
                ),
                card(
                    &results,
                    vec![],
                    vec![],
                    vec![],
                    vec![
                        answer(
                            &w("calc_gst_before"),
                            money(st, g.map(|x| x.excluding)),
                            false,
                        ),
                        answer(
                            &fill("calc_gst_amount", &[&rate_text]),
                            money(st, g.map(|x| x.gst)),
                            false,
                        ),
                        answer(&w("calc_gst_with"), money(st, g.map(|x| x.including)), true),
                    ],
                    &fill("calc_gst_rate_note", &[&rate_text]),
                ),
            ]
        }
        "percent" => {
            let of = num(st, "pct_p1", "")
                .zip(num(st, "pct_y1", ""))
                .map(|(p, y)| calc::tools::percent_of(p, y));
            let what = num(st, "pct_x2", "")
                .zip(num(st, "pct_y2", ""))
                .map(|(x, y)| calc::tools::what_percent(x, y));
            let change = num(st, "pct_a3", "")
                .zip(num(st, "pct_b3", ""))
                .map(|(a, b)| calc::tools::change(a, b));
            let change_text = match change {
                Some(c) if c > 0.0 => fill("calc_rise", &[&pct(st, Some(c))]),
                Some(c) if c < 0.0 => fill("calc_fall", &[&pct(st, Some(-c))]),
                Some(c) if c == 0.0 => w("calc_no_change"),
                _ => "—".into(),
            };
            let d = num(st, "pct_price", "")
                .zip(num(st, "pct_off", ""))
                .map(|(p, o)| calc::tools::discount(p, o));
            vec![
                card(
                    &w("calc_pct_of_title"),
                    vec![
                        tbox(st, &w("calc_percent_word"), "pct_p1", ""),
                        tbox(st, &w("calc_of"), "pct_y1", ""),
                    ],
                    vec![],
                    vec![],
                    vec![],
                    "",
                ),
                card(
                    &w("calc_pct_of_title"),
                    vec![],
                    vec![],
                    vec![],
                    vec![answer(&w("calc_answer"), shown(st, of), true)],
                    "",
                ),
                card(
                    &w("calc_pct_what_title"),
                    vec![
                        tbox(st, &w("calc_number"), "pct_x2", ""),
                        tbox(st, &w("calc_of"), "pct_y2", ""),
                    ],
                    vec![],
                    vec![],
                    vec![],
                    "",
                ),
                card(
                    &w("calc_pct_what_title"),
                    vec![],
                    vec![],
                    vec![],
                    vec![answer(&w("calc_answer"), pct(st, what), true)],
                    "",
                ),
                card(
                    &w("calc_pct_change_title"),
                    vec![
                        tbox(st, &w("calc_from"), "pct_a3", ""),
                        tbox(st, &w("calc_to"), "pct_b3", ""),
                    ],
                    vec![],
                    vec![],
                    vec![],
                    "",
                ),
                card(
                    &w("calc_pct_change_title"),
                    vec![],
                    vec![],
                    vec![],
                    vec![answer(&w("calc_change"), change_text, true)],
                    "",
                ),
                card(
                    &w("calc_discount_title"),
                    vec![
                        tbox(st, &w("calc_price"), "pct_price", ""),
                        tbox(st, &w("calc_percent_off"), "pct_off", ""),
                    ],
                    vec![],
                    vec![],
                    vec![],
                    "",
                ),
                card(
                    &w("calc_discount_title"),
                    vec![],
                    vec![],
                    vec![],
                    vec![
                        answer(&w("calc_you_save"), money(st, d.map(|x| x.save)), false),
                        answer(&w("calc_you_pay"), money(st, d.map(|x| x.pay)), true),
                    ],
                    "",
                ),
            ]
        }
        "split" => {
            let (people, n) = step(st, &w("calc_people"), "split_people", 1, 99, 2);
            let round = chips(
                st,
                "split_round",
                &[("exact", w("calc_exact")), ("up", w("calc_round_up"))],
                "exact",
            );
            let up = field(st, "split_round", "exact") == "up";
            let s = num(st, "split_bill", "")
                .map(|b| calc::tools::split(b, num(st, "split_tip", "10").unwrap_or(0.0), n, up));
            // quick tips: fill the box (0.20.4's 0, 10, 15 and 20%)
            let tip_now = field(st, "split_tip", "10");
            let quick: Vec<ToolChip> = ["0", "10", "15", "20"]
                .iter()
                .map(|q| ToolChip {
                    key: "split_tip".into(),
                    value: (*q).into(),
                    label: format!("{q}%").into(),
                    on: tip_now.trim() == *q,
                })
                .collect();
            vec![
                card(
                    "",
                    vec![
                        tbox(st, &w("calc_bill"), "split_bill", ""),
                        tbox(st, &w("calc_tip_percent"), "split_tip", "10"),
                    ],
                    quick,
                    vec![],
                    vec![],
                    "",
                ),
                card("", vec![], round, vec![people], vec![], ""),
                card(
                    &results,
                    vec![],
                    vec![],
                    vec![],
                    vec![
                        answer(&w("calc_tip"), money(st, s.map(|x| x.tip)), false),
                        answer(&w("calc_total"), money(st, s.map(|x| x.total)), false),
                        answer(&w("calc_each"), money(st, s.map(|x| x.each)), true),
                    ],
                    "",
                ),
            ]
        }
        "loan" => {
            let kind = chips(
                st,
                "loan_kind",
                &[("loan", w("calc_loan")), ("save", w("calc_savings"))],
                "loan",
            );
            let freqs = [
                ("12", w("calc_monthly")),
                ("26", w("calc_fortnightly")),
                ("52", w("calc_weekly")),
            ];
            if field(st, "loan_kind", "loan") == "save" {
                let per = chips(st, "save_per", &freqs, "12");
                let per_year = field(st, "save_per", "12").parse::<i32>().unwrap_or(12);
                let s = calc::tools::savings(
                    num(st, "save_start", "").unwrap_or(0.0),
                    num(st, "save_deposit", "").unwrap_or(0.0),
                    num(st, "save_rate", "").unwrap_or(0.0),
                    num(st, "save_years", "5").unwrap_or(0.0),
                    per_year,
                );
                vec![
                    card("", vec![], kind, vec![], vec![], ""),
                    card(
                        &w("calc_deposits"),
                        vec![
                            tbox(st, &w("calc_start_amount"), "save_start", ""),
                            tbox(st, &w("calc_deposit"), "save_deposit", ""),
                            tbox(st, &w("calc_rate"), "save_rate", ""),
                            tbox(st, &w("calc_years"), "save_years", "5"),
                        ],
                        per,
                        vec![],
                        vec![],
                        "",
                    ),
                    card(
                        &results,
                        vec![],
                        vec![],
                        vec![],
                        vec![
                            answer(&w("calc_balance"), money(st, s.map(|x| x.balance)), true),
                            answer(&w("calc_put_in"), money(st, s.map(|x| x.deposited)), false),
                            answer(
                                &w("calc_interest_earned"),
                                money(st, s.map(|x| x.interest)),
                                false,
                            ),
                        ],
                        &w("calc_savings_note"),
                    ),
                ]
            } else {
                let per = chips(st, "loan_per", &freqs, "12");
                let per_year = field(st, "loan_per", "12").parse::<i32>().unwrap_or(12);
                let l = num(st, "loan_amount", "").and_then(|a| {
                    calc::tools::loan(
                        a,
                        num(st, "loan_rate", "").unwrap_or(0.0),
                        num(st, "loan_years", "30").unwrap_or(0.0),
                        per_year,
                    )
                });
                vec![
                    card("", vec![], kind, vec![], vec![], ""),
                    card(
                        &w("calc_repayments"),
                        vec![
                            tbox(st, &w("calc_loan_amount"), "loan_amount", ""),
                            tbox(st, &w("calc_rate"), "loan_rate", ""),
                            tbox(st, &w("calc_years"), "loan_years", "30"),
                        ],
                        per,
                        vec![],
                        vec![],
                        "",
                    ),
                    card(
                        &results,
                        vec![],
                        vec![],
                        vec![],
                        vec![
                            answer(
                                &w("calc_each_repayment"),
                                money(st, l.map(|x| x.repayment)),
                                true,
                            ),
                            answer(
                                &w("calc_repayment_count"),
                                l.map(|x| x.count.to_string()).unwrap_or_else(|| "—".into()),
                                false,
                            ),
                            answer(&w("calc_total_paid"), money(st, l.map(|x| x.total)), false),
                            answer(
                                &w("calc_total_interest"),
                                money(st, l.map(|x| x.interest)),
                                false,
                            ),
                        ],
                        &w("calc_loan_note"),
                    ),
                ]
            }
        }
        "fuel" => {
            let metric =
                plenty_ui::region::Region::new(st.saved.shared.region.clone(), "AU", None, None)
                    .metric();
            let cents_a_litre = st.saved.settings.fuel_cents;
            let price_label = w(if !metric {
                "calc_price_gal"
            } else if cents_a_litre {
                "calc_price_cents"
            } else {
                "calc_price_dollars"
            });
            let both = chips(
                st,
                "fuel_both",
                &[("one", w("calc_one_way")), ("both", w("calc_return_trip"))],
                "one",
            );
            let (people, n) = step(st, &w("calc_people_sharing"), "fuel_people", 1, 99, 1);
            let price = num(st, "fuel_price", "").map(|p| {
                if metric && cents_a_litre {
                    p / 100.0
                } else {
                    p
                }
            });
            let t = num(st, "fuel_dist", "")
                .zip(num(st, "fuel_use", ""))
                .zip(price)
                .and_then(|((d, u), p)| {
                    calc::tools::trip(d, u, p, field(st, "fuel_both", "one") == "both", n, metric)
                });
            let litres = t
                .map(|x| {
                    st.marks().shown(&calc::show::format(
                        &Num::from_f64(x.fuel),
                        Some(1),
                        st.saved.settings.grouping,
                    ))
                })
                .unwrap_or_else(|| "—".into());
            vec![
                card(
                    "",
                    vec![
                        tbox(
                            st,
                            &w(if metric {
                                "calc_distance_km"
                            } else {
                                "calc_distance_mi"
                            }),
                            "fuel_dist",
                            "",
                        ),
                        tbox(
                            st,
                            &w(if metric {
                                "calc_use_l100"
                            } else {
                                "calc_use_mpg"
                            }),
                            "fuel_use",
                            "",
                        ),
                        tbox(st, &price_label, "fuel_price", ""),
                    ],
                    both,
                    vec![people],
                    vec![],
                    "",
                ),
                card(
                    &results,
                    vec![],
                    vec![],
                    vec![],
                    vec![
                        answer(
                            &w(if metric {
                                "calc_fuel_litres"
                            } else {
                                "calc_fuel_gallons"
                            }),
                            litres,
                            false,
                        ),
                        answer(&w("calc_trip_cost"), money(st, t.map(|x| x.cost)), true),
                        answer(&w("calc_each"), money(st, t.map(|x| x.each)), false),
                    ],
                    "",
                ),
            ]
        }
        "bases" => {
            // type in any base; the others follow (0.20.4: the last box typed in wins)
            let from = field(st, "bases_from", "10");
            let base: u32 = from.parse().unwrap_or(10);
            let v = calc::tools::parse_base(&field(st, &format!("bases_{base}"), ""), base);
            let b = |label: &str, k: u32| {
                let text = if k == base {
                    field(st, &format!("bases_{k}"), "")
                } else {
                    v.map(|x| calc::tools::show_base(x, k)).unwrap_or_default()
                };
                ToolBox {
                    label: label.into(),
                    key: format!("bases_{k}").into(),
                    text: text.into(),
                }
            };
            vec![card(
                "",
                vec![
                    b(&w("calc_decimal"), 10),
                    b(&w("calc_binary"), 2),
                    b(&w("calc_octal"), 8),
                    b(&w("calc_hex"), 16),
                ],
                vec![],
                vec![],
                vec![],
                &w("calc_bases_note"),
            )]
        }
        "dates" => {
            let kind = chips(
                st,
                "date_kind",
                &[("between", w("calc_between")), ("add", w("calc_add_take"))],
                "between",
            );
            if field(st, "date_kind", "between") == "add" {
                let dir = chips(
                    st,
                    "date_dir",
                    &[("add", w("calc_add")), ("take", w("calc_take_away"))],
                    "add",
                );
                let whole = |k: &str| {
                    field(st, k, "")
                        .trim()
                        .parse::<i32>()
                        .unwrap_or(0)
                        .clamp(-100_000, 100_000)
                };
                let r = calc::tools::add(
                    date_field(st, "date_start"),
                    whole("date_y"),
                    whole("date_m"),
                    whole("date_w"),
                    whole("date_d"),
                    field(st, "date_dir", "add") == "take",
                );
                let mut input = card(
                    "",
                    vec![
                        tbox(st, &w("calc_years"), "date_y", ""),
                        tbox(st, &w("calc_months"), "date_m", ""),
                        tbox(st, &w("calc_weeks"), "date_w", ""),
                        tbox(st, &w("calc_days"), "date_d", ""),
                    ],
                    dir,
                    vec![],
                    vec![],
                    "",
                );
                input.dates = model(vec![tdate(st, &w("calc_start_date"), "date_start")]);
                vec![
                    card("", vec![], kind, vec![], vec![], ""),
                    input,
                    card(
                        &results,
                        vec![],
                        vec![],
                        vec![],
                        vec![
                            answer(
                                &w("calc_date_result"),
                                r.map(|d| date_text(st, d)).unwrap_or_else(|| "—".into()),
                                true,
                            ),
                            answer(
                                &w("calc_day_of_week"),
                                r.map(day_name).unwrap_or_else(|| "—".into()),
                                false,
                            ),
                        ],
                        "",
                    ),
                ]
            } else {
                let end = chips(
                    st,
                    "date_end",
                    &[
                        ("no", w("calc_end_not_counted")),
                        ("yes", w("calc_end_counted")),
                    ],
                    "no",
                );
                let b = calc::tools::between(
                    date_field(st, "date_from"),
                    date_field(st, "date_to"),
                    field(st, "date_end", "no") == "yes",
                );
                let mut input = card("", vec![], end, vec![], vec![], "");
                input.dates = model(vec![
                    tdate(st, &w("calc_from"), "date_from"),
                    tdate(st, &w("calc_to"), "date_to"),
                ]);
                vec![
                    card("", vec![], kind, vec![], vec![], ""),
                    input,
                    card(
                        &results,
                        vec![],
                        vec![],
                        vec![],
                        vec![
                            answer(
                                &w("calc_days"),
                                b.map(|x| x.days.to_string()).unwrap_or_else(|| "—".into()),
                                true,
                            ),
                            answer(
                                &w("calc_weeks_days"),
                                b.map(|x| {
                                    fill(
                                        "calc_w_d",
                                        &[&x.weeks.to_string(), &x.week_days.to_string()],
                                    )
                                })
                                .unwrap_or_else(|| "—".into()),
                                false,
                            ),
                            answer(
                                &w("calc_years_months_days"),
                                b.map(|x| {
                                    fill(
                                        "calc_y_m_d",
                                        &[
                                            &x.years.to_string(),
                                            &x.months.to_string(),
                                            &x.period_days.to_string(),
                                        ],
                                    )
                                })
                                .unwrap_or_else(|| "—".into()),
                                false,
                            ),
                            answer(
                                &w("calc_working_days"),
                                b.map(|x| x.working_days.to_string())
                                    .unwrap_or_else(|| "—".into()),
                                false,
                            ),
                        ],
                        &w("calc_working_days_note"),
                    ),
                ]
            }
        }
        "unit_price" => {
            use calc::tools::{cheapest, per_base, per_shown, Measure};
            let count = field(st, "up_count", "2")
                .parse::<usize>()
                .unwrap_or(2)
                .clamp(2, MAX_ITEMS);
            let measure = |i: usize| match field(st, &format!("up_m_{i}"), "G").as_str() {
                "KG" => Measure::Kg,
                "ML" => Measure::Ml,
                "L" => Measure::L,
                "EACH" => Measure::Each,
                _ => Measure::G,
            };
            let per: Vec<(Option<f64>, i32)> = (0..count)
                .map(|i| {
                    let m = measure(i);
                    let p = num(st, &format!("up_p_{i}"), "")
                        .zip(num(st, &format!("up_s_{i}"), ""))
                        .and_then(|(p, s)| per_base(p, s, m));
                    (p, m.kind())
                })
                .collect();
            let best = cheapest(&per);
            let mut out = Vec::new();
            for i in 0..count {
                let letter = char::from(b'A' + i as u8).to_string();
                let m = measure(i);
                let opts: Vec<(&str, String)> = [
                    ("G", Measure::G),
                    ("KG", Measure::Kg),
                    ("ML", Measure::Ml),
                    ("L", Measure::L),
                    ("EACH", Measure::Each),
                ]
                .iter()
                .map(|(k, x)| (*k, x.label().to_string()))
                .collect();
                let mut ch = chips(st, &format!("up_m_{i}"), &opts, "G");
                if i >= 2 {
                    ch.push(ToolChip {
                        key: "up_remove".into(),
                        value: i.to_string().into(),
                        label: fill("calc_remove_item", &[&letter]).into(),
                        on: false,
                    });
                }
                let line = match per.get(i).and_then(|x| x.0) {
                    None => "—".to_string(),
                    Some(p) => {
                        let s = match m.kind() {
                            2 => fill("calc_per_each", &[&money(st, Some(p))]),
                            0 => fill(
                                "calc_per_weight",
                                &[
                                    &money(st, Some(per_shown(p, m, false))),
                                    &money(st, Some(per_shown(p, m, true))),
                                ],
                            ),
                            _ => fill(
                                "calc_per_volume",
                                &[
                                    &money(st, Some(per_shown(p, m, false))),
                                    &money(st, Some(per_shown(p, m, true))),
                                ],
                            ),
                        };
                        if best == Some(i) {
                            format!("{s}  ·  {}", w("calc_cheapest"))
                        } else {
                            s
                        }
                    }
                };
                let heading = fill("calc_item", &[&letter]);
                out.push(card(
                    &heading,
                    vec![
                        tbox(st, &w("calc_price"), &format!("up_p_{i}"), ""),
                        tbox(st, &w("calc_size"), &format!("up_s_{i}"), ""),
                    ],
                    ch,
                    vec![],
                    vec![],
                    "",
                ));
                out.push(card(
                    &heading,
                    vec![],
                    vec![],
                    vec![],
                    vec![answer(&heading, line, best == Some(i))],
                    "",
                ));
            }
            if count < MAX_ITEMS {
                out.push(card(
                    "",
                    vec![],
                    vec![ToolChip {
                        key: "up_add".into(),
                        value: "".into(),
                        label: w("calc_add_item").into(),
                        on: false,
                    }],
                    vec![],
                    vec![],
                    &w("calc_unit_price_note"),
                ));
            } else {
                out.push(card(
                    "",
                    vec![],
                    vec![],
                    vec![],
                    vec![],
                    &w("calc_unit_price_note"),
                ));
            }
            out
        }
        _ => vec![card(
            "",
            vec![],
            vec![],
            vec![],
            vec![],
            &w("calc_new_coming"),
        )],
    }
}

/// Puts a tool's cards on screen.
pub fn show(win: &crate::CalcWindow, st: &State) {
    let mode = st.mode().to_string();
    win.set_tool_cards(ModelRc::new(VecModel::from(cards(st, &mode))));
    win.set_tool_tip(w("calc_tool_tip").into());
    win.set_mode_name(SharedString::from(
        calc::modes::of(&mode).map_or("", |m| m.name),
    ));
}

/// What a box's edit means: its field, and for number bases which base was typed in.
pub fn edited(st: &mut State, key: &str, text: &str) {
    let text: String = text.chars().take(60).collect();
    if let Some(b) = key.strip_prefix("bases_") {
        st.saved.own.fields.insert("bases_from".into(), b.into());
    }
    st.saved.own.fields.insert(key.into(), text);
}

/// After typing in a box: only the answers (and the other boxes' text, for number bases) change, in place, so the
/// box being typed in keeps its place and focus.
pub fn refresh(win: &crate::CalcWindow, st: &State, typed: &str) {
    use slint::Model;
    let new = cards(st, st.mode());
    let cur = win.get_tool_cards();
    if cur.row_count() != new.len() {
        show(win, st);
        return;
    }
    for (i, n) in new.iter().enumerate() {
        let Some(mut c) = cur.row_data(i) else {
            continue;
        };
        c.answers = n.answers.clone();
        c.note = n.note.clone();
        for b in 0..c.boxes.row_count() {
            if let (Some(old), Some(nb)) = (c.boxes.row_data(b), n.boxes.row_data(b)) {
                if old.key != typed && old.text != nb.text {
                    c.boxes.set_row_data(b, nb);
                }
            }
        }
        cur.set_row_data(i, c);
    }
}

/// Unit price's Add another item and Remove item (chips with their own keys): true when it was one.
pub fn item_chip(st: &mut State, key: &str, value: &str) -> bool {
    let f = &mut st.saved.own.fields;
    let count = f
        .get("up_count")
        .and_then(|c| c.parse::<usize>().ok())
        .unwrap_or(2)
        .clamp(2, MAX_ITEMS);
    match key {
        "up_add" => {
            f.insert("up_count".into(), (count + 1).min(MAX_ITEMS).to_string());
            true
        }
        "up_remove" => {
            let Ok(i) = value.parse::<usize>() else {
                return true;
            };
            // the items after this one move up (0.20.4)
            for j in i..count.saturating_sub(1) {
                for k in ["p", "s", "m"] {
                    let next = f
                        .get(&format!("up_{k}_{}", j + 1))
                        .cloned()
                        .unwrap_or_default();
                    f.insert(format!("up_{k}_{j}"), next);
                }
            }
            for k in ["p", "s", "m"] {
                f.insert(format!("up_{k}_{}", count - 1), String::new());
            }
            f.insert(
                "up_count".into(),
                count.saturating_sub(1).max(2).to_string(),
            );
            true
        }
        _ => false,
    }
}
