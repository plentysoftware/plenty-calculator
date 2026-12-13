//! The tools new in the rewrite (design handover 1.0.0, §6), on the shared tool screen; Trip cost's Electric kind;
//! Round cash to 5c's cash totals in GST and Tip and split.

use calc::new_tools as nt;
use calc::Num;

use crate::tools_ui::{answer, card, chips, field, model, money, num, shown, step, tbox};
use crate::words::{fill, w};
use crate::{State, ToolCardData, ToolChip, ToolDate};

fn metric(st: &State) -> bool {
    st.region().metric()
}

fn kind_card(st: &State, key: &str, options: &[(&str, String)], default: &str) -> ToolCardData {
    card(
        "",
        vec![],
        chips(st, key, options, default),
        vec![],
        vec![],
        "",
    )
}

fn plain(st: &State, v: Option<f64>, places: u32) -> String {
    match v {
        Some(v) if v.is_finite() => st.marks().shown(&calc::show::format(
            &Num::from_f64(v),
            Some(places),
            st.saved.settings.grouping,
        )),
        _ => "—".into(),
    }
}

fn hm(st: &State, key: &str, default: (u32, u32)) -> (u32, u32) {
    let t = field(st, key, "");
    let mut it = t.split(':').map(|x| x.trim().parse::<u32>().ok());
    match (it.next().flatten(), it.next().flatten()) {
        (Some(h), Some(m)) if h < 24 && m < 60 => (h, m),
        _ => default,
    }
}

/// A time as Format writes times: "9:00 am" or "09:00".
fn time_text(st: &State, (h, m): (u32, u32)) -> String {
    let h24 = st.region().use_24_hour();
    plenty_ui::when::time(i64::from(h) * 3_600_000 + i64::from(m) * 60_000, 0, h24)
}

/// A time field as the picker opens on it.
pub fn time_of(st: &State, key: &str) -> (u32, u32) {
    hm(
        st,
        key,
        if key == "time_finish" {
            (17, 0)
        } else {
            (9, 0)
        },
    )
}

/// The cards for a new tool, or for Trip cost's Electric kind; None for any other mode.
pub fn cards(st: &State, mode: &str) -> Option<Vec<ToolCardData>> {
    let results = w("calc_results");
    let out = match mode {
        "pay" => {
            let per_opts = [
                ("hour", w("calc_nt_hour")),
                ("day", w("calc_nt_day")),
                ("week", w("calc_nt_week")),
                ("fortnight", w("calc_nt_fortnight")),
                ("month", w("calc_nt_month")),
                ("year", w("calc_nt_year")),
            ];
            let per = field(st, "pay_per", "hour");
            let p = num(st, "pay_amount", "").and_then(|a| {
                nt::pay(
                    a,
                    &per,
                    num(st, "pay_hours", "38").unwrap_or(0.0),
                    num(st, "pay_days", "5").unwrap_or(0.0),
                )
            });
            vec![
                card(
                    "",
                    vec![
                        tbox(st, &w("calc_nt_pay"), "pay_amount", ""),
                        tbox(st, &w("calc_nt_hours_week"), "pay_hours", "38"),
                        tbox(st, &w("calc_nt_days_week"), "pay_days", "5"),
                    ],
                    chips(st, "pay_per", &per_opts, "hour"),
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
                        answer(&w("calc_nt_hourly"), money(st, p.map(|x| x.hourly)), false),
                        answer(&w("calc_nt_daily"), money(st, p.map(|x| x.daily)), false),
                        answer(&w("calc_nt_weekly"), money(st, p.map(|x| x.weekly)), true),
                        answer(
                            &w("calc_nt_fortnightly"),
                            money(st, p.map(|x| x.fortnightly)),
                            false,
                        ),
                        answer(
                            &w("calc_nt_monthly"),
                            money(st, p.map(|x| x.monthly)),
                            false,
                        ),
                        answer(&w("calc_nt_yearly"), money(st, p.map(|x| x.yearly)), false),
                    ],
                    &w("calc_nt_pay_note"),
                ),
            ]
        }
        "time" => {
            let kind = kind_card(
                st,
                "time_kind",
                &[("shift", w("calc_nt_shift")), ("add", w("calc_nt_addtake"))],
                "shift",
            );
            if field(st, "time_kind", "shift") == "add" {
                let mut total = 0i64;
                let mut rows = Vec::new();
                for i in 0..4 {
                    let h = num(st, &format!("time_h{i}"), "").unwrap_or(0.0) as i64;
                    let m = num(st, &format!("time_m{i}"), "").unwrap_or(0.0) as i64;
                    let take = field(st, &format!("time_s{i}"), "add") == "take";
                    total += if take { -(h * 60 + m) } else { h * 60 + m };
                    let sign = chips(
                        st,
                        &format!("time_s{i}"),
                        &[("add", "+".to_string()), ("take", "−".to_string())],
                        "add",
                    );
                    rows.push(card(
                        "",
                        vec![
                            tbox(st, &w("calc_nt_hours"), &format!("time_h{i}"), ""),
                            tbox(st, &w("calc_nt_minutes"), &format!("time_m{i}"), ""),
                        ],
                        sign,
                        vec![],
                        vec![],
                        "",
                    ));
                }
                let mut out = vec![kind];
                out.extend(rows);
                out.push(card(
                    &results,
                    vec![],
                    vec![],
                    vec![],
                    vec![
                        answer(&w("calc_nt_total"), nt::hours_minutes(total), true),
                        answer(&w("calc_nt_in_hours"), nt::in_hours(total), false),
                    ],
                    &w("calc_nt_time_note"),
                ));
                out
            } else {
                let (s, f) = (time_of(st, "time_start"), time_of(st, "time_finish"));
                let mins =
                    nt::shift_minutes(s, f, num(st, "time_break", "0").unwrap_or(0.0) as i64);
                let mut input = card(
                    "",
                    vec![tbox(st, &w("calc_nt_break"), "time_break", "0")],
                    vec![],
                    vec![],
                    vec![],
                    "",
                );
                input.dates = model(vec![
                    ToolDate {
                        label: w("calc_nt_start").into(),
                        key: "time_start".into(),
                        text: time_text(st, s).into(),
                    },
                    ToolDate {
                        label: w("calc_nt_finish").into(),
                        key: "time_finish".into(),
                        text: time_text(st, f).into(),
                    },
                ]);
                let mut out = vec![
                    kind,
                    input,
                    card(
                        &results,
                        vec![],
                        vec![ToolChip {
                            key: "week_add".into(),
                            value: mins.to_string().into(),
                            label: w("calc_nt_week_add").into(),
                            on: false,
                        }],
                        vec![],
                        vec![
                            answer(&w("calc_nt_worked"), nt::hours_minutes(mins), true),
                            answer(&w("calc_nt_in_hours"), nt::in_hours(mins), false),
                        ],
                        &w("calc_nt_time_note"),
                    ),
                ];
                if let Some(c) = week_card(st) {
                    out.push(c);
                }
                out
            }
        }
        "power" => {
            let price_default = st
                .saved
                .settings
                .power_price
                .map(|p| format!("{p}"))
                .unwrap_or_default();
            let p = num(st, "power_watts", "").and_then(|wt| {
                nt::power(
                    wt,
                    num(st, "power_hours", "1").unwrap_or(0.0),
                    num(st, "power_price", &price_default).unwrap_or(0.0),
                )
            });
            vec![
                card(
                    "",
                    vec![
                        tbox(st, &w("calc_nt_watts"), "power_watts", ""),
                        tbox(st, &w("calc_nt_hours_day"), "power_hours", "1"),
                        tbox(st, &w("calc_nt_price_kwh"), "power_price", &price_default),
                    ],
                    vec![],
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
                            &w("calc_nt_energy_day"),
                            plain(st, p.map(|x| x.kwh_day), 2),
                            false,
                        ),
                        answer(&w("calc_nt_cost_hour"), money(st, p.map(|x| x.hour)), false),
                        answer(&w("calc_nt_cost_day"), money(st, p.map(|x| x.day)), true),
                        answer(&w("calc_nt_a_week"), money(st, p.map(|x| x.week)), false),
                        answer(&w("calc_nt_a_month"), money(st, p.map(|x| x.month)), false),
                        answer(&w("calc_nt_a_year"), money(st, p.map(|x| x.year)), false),
                    ],
                    &w("calc_nt_power_note"),
                ),
            ]
        }
        "fuel" if field(st, "fuel_kind", "petrol") == "electric" => {
            let m = metric(st);
            let price_default = st
                .saved
                .settings
                .power_price
                .map(|p| format!("{p}"))
                .unwrap_or_default();
            let both = chips(
                st,
                "fuel_both",
                &[("one", w("calc_one_way")), ("both", w("calc_return_trip"))],
                "one",
            );
            let (people, n) = step(st, &w("calc_people_sharing"), "fuel_people", 1, 99, 1);
            let t = num(st, "fuel_dist", "")
                .zip(num(st, "ev_use", ""))
                .and_then(|(d, u)| {
                    nt::trip_electric(
                        d,
                        u,
                        num(st, "ev_price", &price_default).unwrap_or(0.0),
                        field(st, "fuel_both", "one") == "both",
                        n,
                    )
                });
            vec![
                kind_card(
                    st,
                    "fuel_kind",
                    &[
                        ("petrol", w("calc_nt_petrol")),
                        ("electric", w("calc_nt_electric")),
                    ],
                    "petrol",
                ),
                card(
                    "",
                    vec![
                        tbox(
                            st,
                            &w(if m {
                                "calc_distance_km"
                            } else {
                                "calc_distance_mi"
                            }),
                            "fuel_dist",
                            "",
                        ),
                        tbox(
                            st,
                            &w(if m {
                                "calc_nt_use_kwh"
                            } else {
                                "calc_nt_use_kwh_mi"
                            }),
                            "ev_use",
                            "",
                        ),
                        tbox(st, &w("calc_nt_price_kwh"), "ev_price", &price_default),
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
                            &w("calc_nt_power_needed"),
                            plain(st, t.map(|x| x.0), 1),
                            false,
                        ),
                        answer(&w("calc_trip_cost"), money(st, t.map(|x| x.1)), true),
                        answer(&w("calc_each"), money(st, t.map(|x| x.2)), false),
                    ],
                    &w("calc_nt_electric_note"),
                ),
            ]
        }
        "paint" => {
            let kind = kind_card(
                st,
                "paint_kind",
                &[
                    ("paint", w("calc_nt_paint")),
                    ("tiles", w("calc_nt_tiles")),
                    ("concrete", w("calc_nt_concrete")),
                ],
                "paint",
            );
            match field(st, "paint_kind", "paint").as_str() {
                "tiles" => {
                    let r = num(st, "tile_len", "")
                        .zip(num(st, "tile_wid", ""))
                        .zip(num(st, "tile_w", "").zip(num(st, "tile_l", "")))
                        .and_then(|((l, wd), tile)| {
                            nt::tiles(
                                l,
                                wd,
                                tile,
                                num(st, "tile_extra", "10").unwrap_or(0.0),
                                num(st, "tile_box", ""),
                            )
                        });
                    let mut answers = vec![
                        answer(&w("calc_nt_area"), plain(st, r.map(|x| x.0), 2), false),
                        answer(
                            &w("calc_nt_tiles_needed"),
                            plain(st, r.map(|x| x.1), 0),
                            true,
                        ),
                    ];
                    if let Some(b) = r.and_then(|x| x.2) {
                        answers.push(answer(&w("calc_nt_boxes"), plain(st, Some(b), 0), false));
                    }
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, &w("calc_nt_length"), "tile_len", ""),
                                tbox(st, &w("calc_nt_width"), "tile_wid", ""),
                                tbox(st, &w("calc_nt_tile_w"), "tile_w", ""),
                                tbox(st, &w("calc_nt_tile_l"), "tile_l", ""),
                                tbox(st, &w("calc_nt_extra"), "tile_extra", "10"),
                                tbox(st, &w("calc_nt_per_box"), "tile_box", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(&results, vec![], vec![], vec![], answers, ""),
                    ]
                }
                "concrete" => {
                    let r =
                        num(st, "con_len", "")
                            .zip(num(st, "con_wid", ""))
                            .and_then(|(l, wd)| {
                                nt::concrete(
                                    l,
                                    wd,
                                    num(st, "con_depth", "100").unwrap_or(0.0),
                                    num(st, "con_bag", ""),
                                )
                            });
                    let mut answers = vec![answer(
                        &w("calc_nt_volume"),
                        plain(st, r.map(|x| x.0), 2),
                        true,
                    )];
                    if let Some(b) = r.and_then(|x| x.1) {
                        answers.push(answer(&w("calc_nt_bags"), plain(st, Some(b), 0), false));
                    }
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, &w("calc_nt_length"), "con_len", ""),
                                tbox(st, &w("calc_nt_width"), "con_wid", ""),
                                tbox(st, &w("calc_nt_depth"), "con_depth", "100"),
                                tbox(st, &w("calc_nt_bag"), "con_bag", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(&results, vec![], vec![], vec![], answers, ""),
                    ]
                }
                _ => {
                    let cover_default = format!("{}", st.saved.settings.paint_cover);
                    let ceiling = chips(
                        st,
                        "paint_ceiling",
                        &[
                            ("no", w("calc_nt_walls_only")),
                            ("yes", w("calc_nt_ceiling")),
                        ],
                        "no",
                    );
                    let r = num(st, "paint_len", "")
                        .zip(num(st, "paint_wid", ""))
                        .zip(num(st, "paint_hgt", ""))
                        .and_then(|((l, wd), h)| {
                            nt::paint(
                                l,
                                wd,
                                h,
                                num(st, "paint_away", "0").unwrap_or(0.0),
                                num(st, "paint_coats", "2").unwrap_or(2.0),
                                field(st, "paint_ceiling", "no") == "yes",
                                num(st, "paint_covers", &cover_default).unwrap_or(16.0),
                            )
                        });
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, &w("calc_nt_room_length"), "paint_len", ""),
                                tbox(st, &w("calc_nt_room_width"), "paint_wid", ""),
                                tbox(st, &w("calc_nt_room_height"), "paint_hgt", ""),
                                tbox(st, &w("calc_nt_take_away"), "paint_away", "0"),
                                tbox(st, &w("calc_nt_coats"), "paint_coats", "2"),
                                tbox(st, &w("calc_nt_covers"), "paint_covers", &cover_default),
                            ],
                            ceiling,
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
                                    &w("calc_nt_area_paint"),
                                    plain(st, r.map(|x| x.0), 1),
                                    false,
                                ),
                                answer(
                                    &w("calc_nt_paint_needed"),
                                    plain(st, r.map(|x| x.1), 1),
                                    true,
                                ),
                            ],
                            &w("calc_nt_paint_note"),
                        ),
                    ]
                }
            }
        }
        "speed" => {
            let m = metric(st);
            let time = match (num(st, "sdt_h", ""), num(st, "sdt_m", "")) {
                (None, None) => None,
                (h, mm) => Some(h.unwrap_or(0.0) + mm.unwrap_or(0.0) / 60.0),
            };
            let r =
                nt::speed_distance_time(num(st, "sdt_speed", ""), num(st, "sdt_dist", ""), time);
            let missing = match (num(st, "sdt_speed", ""), num(st, "sdt_dist", ""), time) {
                (None, Some(_), Some(_)) => (
                    w(if m {
                        "calc_nt_speed"
                    } else {
                        "calc_nt_speed_mi"
                    }),
                    plain(st, r.map(|x| x.0), 2),
                ),
                (Some(_), None, Some(_)) => (
                    w(if m {
                        "calc_nt_distance"
                    } else {
                        "calc_nt_distance_mi"
                    }),
                    plain(st, r.map(|x| x.1), 2),
                ),
                _ => (
                    w("calc_nt_time_h"),
                    r.map(|x| nt::hours_minutes((x.2 * 60.0).round() as i64))
                        .unwrap_or_else(|| "—".into()),
                ),
            };
            vec![
                card(
                    "",
                    vec![
                        tbox(
                            st,
                            &w(if m {
                                "calc_nt_speed"
                            } else {
                                "calc_nt_speed_mi"
                            }),
                            "sdt_speed",
                            "",
                        ),
                        tbox(
                            st,
                            &w(if m {
                                "calc_nt_distance"
                            } else {
                                "calc_nt_distance_mi"
                            }),
                            "sdt_dist",
                            "",
                        ),
                        tbox(st, &w("calc_nt_time_h"), "sdt_h", ""),
                        tbox(st, &w("calc_nt_time_m"), "sdt_m", ""),
                    ],
                    vec![],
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
                        answer(&missing.0, missing.1, true),
                        answer(
                            &w(if m { "calc_nt_pace" } else { "calc_nt_pace_mi" }),
                            plain(st, r.and_then(|x| nt::pace(x.0)), 2),
                            false,
                        ),
                    ],
                    &w("calc_nt_speed_note"),
                ),
            ]
        }
        "ratio" => {
            let kind = kind_card(
                st,
                "ratio_kind",
                &[
                    ("ratio", w("calc_nt_ratio")),
                    ("aspect", w("calc_nt_aspect")),
                    ("scale", w("calc_nt_scale")),
                ],
                "ratio",
            );
            match field(st, "ratio_kind", "ratio").as_str() {
                "aspect" => {
                    let a = num(st, "asp_w", "")
                        .zip(num(st, "asp_h", ""))
                        .and_then(|(wd, h)| nt::aspect(wd, h));
                    let new_h = num(st, "asp_w", "")
                        .zip(num(st, "asp_h", ""))
                        .zip(num(st, "asp_nw", ""))
                        .filter(|((wd, _), _)| *wd != 0.0)
                        .map(|((wd, h), nw)| h * nw / wd);
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, &w("calc_nt_width_px"), "asp_w", ""),
                                tbox(st, &w("calc_nt_height_px"), "asp_h", ""),
                                tbox(st, &w("calc_nt_new_width"), "asp_nw", ""),
                            ],
                            vec![],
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
                                    &w("calc_nt_ratio"),
                                    a.map(|(x, y)| format!("{x}:{y}"))
                                        .unwrap_or_else(|| "—".into()),
                                    true,
                                ),
                                answer(&w("calc_nt_new_height"), shown(st, new_h), false),
                            ],
                            "",
                        ),
                    ]
                }
                "scale" => {
                    let by_text = field(st, "sc_by", "");
                    let percent = by_text.trim_end().ends_with('%');
                    let by = st.marks().number(by_text.trim_end_matches('%').trim());
                    let r = num(st, "sc_amount", "")
                        .zip(by)
                        .map(|(a, b)| nt::scale(a, b, percent));
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, &w("calc_nt_amount"), "sc_amount", ""),
                                tbox(st, &w("calc_nt_scale_by"), "sc_by", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(
                            &results,
                            vec![],
                            vec![],
                            vec![],
                            vec![answer(&w("calc_nt_scaled"), shown(st, r), true)],
                            "",
                        ),
                    ]
                }
                _ => {
                    let r = nt::ratio(
                        num(st, "ra_a", ""),
                        num(st, "ra_b", ""),
                        num(st, "ra_c", ""),
                        num(st, "ra_d", ""),
                    );
                    vec![
                        kind,
                        card(
                            "",
                            vec![
                                tbox(st, "a", "ra_a", ""),
                                tbox(st, "b", "ra_b", ""),
                                tbox(st, "c", "ra_c", ""),
                                tbox(st, "d", "ra_d", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(
                            &results,
                            vec![],
                            vec![],
                            vec![],
                            vec![answer(&w("calc_nt_answer"), shown(st, r), true)],
                            &w("calc_nt_ratio_note"),
                        ),
                    ]
                }
            }
        }
        "stats" => {
            let v = nt::numbers(&field(st, "stats_numbers", ""), st.marks().decimal);
            let s = nt::stats(&v);
            let n = |x: Option<f64>| shown(st, x);
            vec![
                card(
                    &fill("calc_nt_numbers_count", &[&v.len().to_string()]),
                    vec![tbox(st, &w("calc_nt_numbers"), "stats_numbers", "")],
                    vec![],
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
                        answer(&w("calc_nt_count"), v.len().to_string(), false),
                        answer(&w("calc_nt_sum"), n(s.as_ref().map(|x| x.sum)), false),
                        answer(&w("calc_nt_mean"), n(s.as_ref().map(|x| x.mean)), true),
                        answer(&w("calc_nt_median"), n(s.as_ref().map(|x| x.median)), false),
                        answer(
                            &w("calc_nt_mode"),
                            s.as_ref()
                                .map(|x| x.mode.map_or_else(|| w("calc_nt_none"), |m| n(Some(m))))
                                .unwrap_or_else(|| "—".into()),
                            false,
                        ),
                        answer(&w("calc_nt_smallest"), n(s.as_ref().map(|x| x.min)), false),
                        answer(&w("calc_nt_largest"), n(s.as_ref().map(|x| x.max)), false),
                        answer(&w("calc_nt_range"), n(s.as_ref().map(|x| x.range)), false),
                        answer(
                            &w("calc_nt_sd_sample"),
                            n(s.as_ref().and_then(|x| x.sd_sample)),
                            false,
                        ),
                        answer(
                            &w("calc_nt_sd_pop"),
                            n(s.as_ref().map(|x| x.sd_population)),
                            false,
                        ),
                    ],
                    &w("calc_nt_stats_note"),
                ),
            ]
        }
        "equations" => {
            let kind = kind_card(
                st,
                "eq_kind",
                &[
                    ("linear", w("calc_nt_linear")),
                    ("quadratic", w("calc_nt_quadratic")),
                    ("two", w("calc_nt_two")),
                ],
                "linear",
            );
            let g = |k: &str| num(st, k, "");
            match field(st, "eq_kind", "linear").as_str() {
                "quadratic" => {
                    let r = g("eq_qa")
                        .zip(g("eq_qb"))
                        .zip(g("eq_qc"))
                        .map(|((a, b), c)| nt::quadratic(a, b, c));
                    let answers = match r {
                        Some(nt::Quadratic::Two(x1, x2)) => vec![
                            answer("x₁", shown(st, Some(x1)), true),
                            answer("x₂", shown(st, Some(x2)), true),
                        ],
                        Some(nt::Quadratic::One(x)) => vec![answer(
                            &w("calc_nt_one_answer"),
                            format!("x = {}", shown(st, Some(x))),
                            true,
                        )],
                        Some(nt::Quadratic::Complex(re, im)) => vec![answer(
                            &w("calc_nt_no_real"),
                            format!("x = {} ± {}i", shown(st, Some(re)), shown(st, Some(im))),
                            true,
                        )],
                        Some(nt::Quadratic::NotQuadratic) => {
                            vec![answer(&w("calc_nt_not_quadratic"), "—".into(), true)]
                        }
                        None => vec![answer("x", "—".into(), true)],
                    };
                    vec![
                        kind,
                        card(
                            &w("calc_nt_eq_quad"),
                            vec![
                                tbox(st, "a", "eq_qa", ""),
                                tbox(st, "b", "eq_qb", ""),
                                tbox(st, "c", "eq_qc", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(&results, vec![], vec![], vec![], answers, ""),
                    ]
                }
                "two" => {
                    let k = ["eq_a1", "eq_b1", "eq_c1", "eq_a2", "eq_b2", "eq_c2"];
                    let vals: Option<Vec<f64>> = k.iter().map(|x| g(x)).collect();
                    let r = vals.and_then(|v| match v.as_slice() {
                        [a1, b1, c1, a2, b2, c2] => {
                            Some(nt::two_unknowns(*a1, *b1, *c1, *a2, *b2, *c2))
                        }
                        _ => None,
                    });
                    let answers = match r {
                        Some(Some((x, y))) => vec![
                            answer("x", shown(st, Some(x)), true),
                            answer("y", shown(st, Some(y)), true),
                        ],
                        Some(None) => vec![answer(&w("calc_nt_no_single"), "—".into(), true)],
                        None => vec![answer("x", "—".into(), true), answer("y", "—".into(), true)],
                    };
                    let labels = ["a₁", "b₁", "c₁", "a₂", "b₂", "c₂"];
                    vec![
                        kind,
                        card(
                            &w("calc_nt_eq_two"),
                            labels
                                .iter()
                                .zip(k.iter())
                                .map(|(l, key)| tbox(st, l, key, ""))
                                .collect(),
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(&results, vec![], vec![], vec![], answers, ""),
                    ]
                }
                _ => {
                    let r = g("eq_la")
                        .zip(g("eq_lb"))
                        .zip(g("eq_lc"))
                        .and_then(|((a, b), c)| nt::linear(a, b, c));
                    vec![
                        kind,
                        card(
                            &w("calc_nt_eq_linear"),
                            vec![
                                tbox(st, "a", "eq_la", ""),
                                tbox(st, "b", "eq_lb", ""),
                                tbox(st, "c", "eq_lc", ""),
                            ],
                            vec![],
                            vec![],
                            vec![],
                            "",
                        ),
                        card(
                            &results,
                            vec![],
                            vec![],
                            vec![],
                            vec![answer("x", shown(st, r), true)],
                            "",
                        ),
                    ]
                }
            }
        }
        _ => return None,
    };
    Some(out)
}

/// Adds Trip cost's kind chips to the petrol screen, and Round cash to 5c's cash totals to GST and Tip and split.
pub fn extra(st: &State, mode: &str, cards: &mut Vec<ToolCardData>) {
    use slint::Model;
    match mode {
        "fuel" => cards.insert(
            0,
            kind_card(
                st,
                "fuel_kind",
                &[
                    ("petrol", w("calc_nt_petrol")),
                    ("electric", w("calc_nt_electric")),
                ],
                "petrol",
            ),
        ),
        "gst" | "split" if st.saved.settings.cash_round => {
            let add: Vec<(String, Option<f64>)> = if mode == "gst" {
                let includes = field(st, "gst_how", "add") == "out";
                let g = num(st, "gst_amount", "")
                    .map(|a| calc::tools::gst(a, st.saved.settings.gst_rate, includes));
                vec![(w("calc_nt_cash_total"), g.map(|x| nt::cash(x.including)))]
            } else {
                let n = field(st, "split_people", "2")
                    .parse::<i32>()
                    .unwrap_or(2)
                    .clamp(1, 99);
                let s = num(st, "split_bill", "").map(|b| {
                    calc::tools::split(
                        b,
                        num(st, "split_tip", "10").unwrap_or(0.0),
                        n,
                        field(st, "split_round", "exact") == "up",
                    )
                });
                vec![
                    (w("calc_nt_cash_total"), s.map(|x| nt::cash(x.total))),
                    (w("calc_nt_cash_each"), s.map(|x| nt::cash(x.each))),
                ]
            };
            if let Some(c) = cards.iter_mut().rev().find(|c| c.answers.row_count() > 0) {
                let mut rows: Vec<crate::AnswerRowData> = (0..c.answers.row_count())
                    .filter_map(|i| c.answers.row_data(i))
                    .collect();
                rows.extend(
                    add.into_iter()
                        .map(|(l, v)| answer(&l, money(st, v), false)),
                );
                c.answers = model(rows);
            }
        }
        _ => {}
    }
    let _: Option<ToolChip> = None;
}

/// The week's shifts, kept on this phone like typed values: (date, minutes) for each.
fn week(st: &State) -> Vec<(String, i64)> {
    let n = field(st, "week_n", "0")
        .parse::<usize>()
        .unwrap_or(0)
        .min(31);
    (0..n)
        .map(|i| {
            (
                field(st, &format!("week_d{i}"), ""),
                field(st, &format!("week_m{i}"), "0")
                    .parse::<i64>()
                    .unwrap_or(0),
            )
        })
        .collect()
}

fn set_week(st: &mut State, rows: &[(String, i64)]) {
    let f = &mut st.saved.own.fields;
    f.retain(|k, _| !k.starts_with("week_"));
    f.insert("week_n".into(), rows.len().to_string());
    for (i, (d, m)) in rows.iter().enumerate() {
        f.insert(format!("week_d{i}"), d.clone());
        f.insert(format!("week_m{i}"), m.to_string());
    }
}

/// The "This week" card (the handover §6.2): each shift's day (tap to change it, hold to remove), the week total, and
/// Start a new week. None while the week is empty.
fn week_card(st: &State) -> Option<ToolCardData> {
    let rows = week(st);
    if rows.is_empty() {
        return None;
    }
    let total: i64 = rows.iter().map(|(_, m)| m).sum();
    let mut c = card(
        &w("calc_nt_this_week"),
        vec![],
        vec![ToolChip {
            key: "week_new".into(),
            value: "".into(),
            label: w("calc_nt_week_new").into(),
            on: false,
        }],
        vec![],
        vec![answer(
            &w("calc_nt_week_total"),
            format!("{} ({})", nt::hours_minutes(total), nt::in_hours(total)),
            true,
        )],
        &w("calc_nt_week_note"),
    );
    c.dates = model(
        rows.iter()
            .enumerate()
            .map(|(i, (_, m))| ToolDate {
                label: nt::hours_minutes(*m).into(),
                key: format!("week_d{i}").into(),
                text: crate::tools_ui::date_shown(st, &format!("week_d{i}")).into(),
            })
            .collect(),
    );
    Some(c)
}

/// Add to the week (today, this shift), Start a new week: true when it was one of these.
pub fn week_chip(st: &mut State, key: &str, value: &str) -> bool {
    match key {
        "week_add" => {
            let mut rows = week(st);
            if rows.len() < 31 {
                rows.push((
                    crate::tools_ui::today(st).to_string(),
                    value.parse().unwrap_or(0),
                ));
                set_week(st, &rows);
            }
            true
        }
        "week_new" => {
            set_week(st, &[]);
            true
        }
        _ => false,
    }
}

/// Holding a week row removes it.
pub fn week_held(st: &mut State, key: &str) -> bool {
    let Some(i) = key
        .strip_prefix("week_d")
        .and_then(|n| n.parse::<usize>().ok())
    else {
        return false;
    };
    let mut rows = week(st);
    if i < rows.len() {
        rows.remove(i);
        set_week(st, &rows);
    }
    true
}
