//! Plenty Calculator in Rust (design handover 1.0.0): the screens wired to the maths (`calc`), Plenty Core's
//! pieces (`plenty-ui`, `plenty-shell`), and what's kept (`store`). Milestone 1: Basic, Scientific, History, Switch
//! to, Settings, first open, keeping things, and the takeover from 0.20.4.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

mod backups;
mod conv;
mod everything;
mod new_tools_ui;
mod store;
mod tools_ui;
mod words;

use calc::data::Entry;
use calc::pad::{memory_add, Pad};
use calc::region::Marks;
use calc::show::format;
use calc::Num;
use plenty_ui::settings::{make, Page, Value};
use plenty_ui::shared::{Ctx, Nav, Tapped};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use words::{count, fill, w};

slint::include_modules!();
plenty_ui::slint_glue!(CalcWindow, app_icon);
plenty_ui::colour_glue!(CalcWindow, 6);
plenty_ui::lock_glue!(CalcWindow);

/// Calculator's own icons for its own Settings rows (`ui/icons`, made from 0.20.4's).
fn app_icon(name: &str) -> Option<&'static [u8]> {
    match name {
        "calc" => Some(include_bytes!("../ui/icons/calc.svg")),
        "convert" => Some(include_bytes!("../ui/icons/convert.svg")),
        "tools" => Some(include_bytes!("../ui/icons/percent.svg")),
        _ => None,
    }
}

/// The app's own colours (0.20.4's `plenty_default_bar` and `plenty_default_accent`).
const BAR: u32 = 0xB3471D;
const ACCENT: u32 = 0xFF8A4C;

/// Everything on screen and kept.
struct State {
    /// Is this app genuine? (the app's signature against the Plenty app key), asked once at start.
    genuine: Option<bool>,
    saved: store::Saved,
    pad: Pad,
    second: bool,
    nav: Nav,
    hist_query: String,
    /// History's cards, by position on screen: the index into the history list.
    hist_index: Vec<usize>,
    /// The sum a menu is open for.
    held: Option<usize>,
    files: Option<PathBuf>,
    offset: i64,
    picker_query: String,
    /// The shared action waiting for its Confirm.
    confirming: Option<String>,
    /// The screen to go back to after Blocked for privacy.
    ss_back: i32,
    /// The number setting a dialog is open for.
    editing: Option<String>,
    /// The converter's choice list: which (group, from, to) and its values.
    conv_choosing: Option<(String, Vec<String>)>,
    /// A backup password is set (asked of the Keystore at start and when it changes).
    backup_password: bool,
    /// A locked file waiting for its password.
    locked_file: Option<Vec<u8>>,
    /// The phone's region ("AU"), for Format's defaults.
    country: String,
    /// What the password dialog is for: None the backup password; Some("move_save" or "move_share") a copy to protect.
    pass_for: Option<String>,
    /// Choose what to export (None inside) or import (the file): the tick dialog is open.
    picking: Option<Option<Vec<u8>>>,
    /// History's sums chosen by holding (their places in the list); choosing while not empty.
    chosen: Vec<usize>,
}

impl State {
    /// The region: the person's choices, or the phone's.
    fn region(&self) -> plenty_ui::region::Region {
        plenty_ui::region::Region::new(self.saved.shared.region.clone(), &self.country, None, None)
    }

    fn marks(&self) -> Marks {
        let r = self.region();
        let d = r.defaults();
        Marks::clean(d.decimal, d.thousands)
    }

    fn degrees(&self) -> bool {
        self.saved.settings.degrees
    }

    /// A number as Calculator shows it: a fraction when that's on and it is one; the places and marks chosen.
    fn show(&self, v: &Num) -> String {
        let s = &self.saved.settings;
        if s.fractions {
            if let Some(f) = calc::tools::fraction(v.f64(), 10_000) {
                return self
                    .marks()
                    .shown(&calc::tools::show_fraction(&f, s.mixed, s.grouping));
            }
        }
        self.marks()
            .shown(&format(v, s.places_or_none(), s.grouping))
    }

    fn mode(&self) -> &str {
        if self.saved.own.mode.is_empty() {
            "basic"
        } else {
            &self.saved.own.mode
        }
    }

    fn keep(&mut self) {
        self.saved.own.keys = self.pad.keys.clone();
        self.saved.own.ans = self.pad.answer.map_or(0.0, Num::f64);
        if let Some(f) = &self.files {
            store::save(f, &self.saved);
        }
    }

    fn ctx(&self) -> Ctx {
        let numbers = make::opens(&w("calc_new_numbers"), "calc", "calc_numbers");
        let converter = make::opens(&w("calc_mode_converter"), "convert", "calc_converter");
        let tools = make::opens(&w("calc_new_tools"), "tools", "calc_tools");
        Ctx {
            app: plenty_ui::settings::App {
                name: w("app_name"),
                description: w("calc_new_settings_desc"),
                connect: false,
                other_sync: false,
                backups: true,
                bin: true,
                own: vec![make::section(
                    Some(&w("calc_new_calculator_label")),
                    vec![numbers, converter, tools],
                )],
                notifications: false,
                permissions: false,
                advanced: false,
                help_page: Some("https://github.com/plentysoftware/plenty-calculator#help".into()),
                version: VERSION.into(),
                home_assistant: false,
                widgets: vec![],
                bottom_bar: false,
                // the app's file can carry a password; Calculator has no Plenty Connect
                export: plenty_ui::settings::Export {
                    password: true,
                    connect: false,
                },
            },
            bar: BAR,
            accent: ACCENT,
            phone_country: self.country.clone(),
            today: jiff::Timestamp::from_millisecond(now_ms() + self.offset)
                .map(|t| {
                    let d = t.to_zoned(jiff::tz::TimeZone::UTC).date();
                    (i32::from(d.year()), d.month() as u32, d.day() as u32)
                })
                .unwrap_or((2026, 1, 1)),
            licence: "GPL-3.0-only".into(),
            credits: vec![
                "Slint".into(),
                "rust_decimal".into(),
                "jiff".into(),
                "serde_json".into(),
            ],
            // Send to a phone nearby over the Wi-Fi (0.20.4 had the internet permission, so it offered it)
            internet: true,
            your_data: vec![make::section(
                Some(&w("calc_new_data_label")),
                vec![
                    make::action(
                        &w("calc_new_export"),
                        Some(&w("calc_new_export_info")),
                        "calc_export",
                        None,
                        false,
                    ),
                    make::action(
                        &w("calc_new_import"),
                        Some(&w("calc_new_import_info")),
                        "calc_import",
                        None,
                        false,
                    ),
                ],
            )],
            lock: (self.saved.lock.on, self.saved.lock.after_ms),
            // Going online (Plenty Core 0.11.0): Calculator's only one is the currency rates
            online: vec![make::toggle(
                &w("calc_online_rates"),
                Some(&w("calc_currency_rates_info")),
                "currency",
                self.saved.settings.currency == calc::data::CURRENCY_ON,
                None,
            )],
            phone_first_day: None,
            privacy: self.privacy(),
        }
    }

    /// The privacy round's pieces Calculator turns on (Plenty Core 0.33.0's `privacy_round`): offline mode, a proxy
    /// or Tor for the currency rates, What this app sent, Share privately and plain file names (it shares its export),
    /// Lock exports, and Is this app genuine? in About.
    fn privacy(&self) -> plenty_ui::privacy::Privacy {
        plenty_shell::privacy_round::privacy(pieces(), self.genuine, now_ms(), self.offset)
    }
}

thread_local! {
    /// What the app does as it's left (false) and comes back (true): App lock's clock.
    static LIFE: RefCell<Option<Box<dyn Fn(bool)>>> = const { RefCell::new(None) };
}

/// Android's Stop (false) and Start (true), from the app's start-up (android.rs).
pub(crate) fn lifecycle(back: bool) {
    LIFE.with(|l| {
        if let Some(f) = l.borrow().as_ref() {
            f(back);
        }
    });
}

/// Calculator's own Settings pages (handover §7.2 to §7.4).
fn own_page(st: &State, id: &str) -> Option<Page> {
    let s = &st.saved.settings;
    let b = Value::Bool;
    match id {
        "calc_numbers" => {
            let mut places = vec![(Value::Int(-1), w("calc_new_auto"))];
            places.extend([0, 2, 4, 6, 8, 10].map(|p| (Value::Int(p), p.to_string())));
            let mut numbers = vec![
                make::choice(
                    &w("calc_angles"),
                    Some(&w("calc_angles_info")),
                    "degrees",
                    vec![(b(true), w("calc_degrees")), (b(false), w("calc_radians"))],
                    b(s.degrees),
                ),
                make::choice(
                    &w("calc_new_places"),
                    Some(&w("calc_new_places_info")),
                    "places",
                    places,
                    Value::Int(s.places),
                ),
                make::toggle(
                    &w("calc_new_thousands"),
                    None,
                    "grouping",
                    s.grouping,
                    Some(&w("calc_new_thousands_line")),
                ),
                make::toggle(
                    &w("calc_fractions"),
                    Some(&w("calc_fractions_info")),
                    "fractions",
                    s.fractions,
                    None,
                ),
            ];
            if s.fractions {
                numbers.push(make::choice(
                    &w("calc_new_mixed"),
                    Some(&w("calc_new_mixed_info")),
                    "mixed",
                    vec![
                        (b(true), w("calc_new_mixed_yes")),
                        (b(false), w("calc_new_mixed_no")),
                    ],
                    b(s.mixed),
                ));
            }
            let opens = vec![
                (Value::Text("last".into()), w("calc_new_left_off")),
                (Value::Text("basic".into()), w("calc_mode_basic")),
                (Value::Text("scientific".into()), w("calc_mode_scientific")),
                (Value::Text("converter".into()), w("calc_mode_converter")),
            ];
            let unpinned = st
                .saved
                .data
                .history
                .list
                .iter()
                .filter(|e| !e.pinned)
                .count();
            Some(make::page(
                "calc_numbers",
                &w("calc_new_numbers"),
                &w("calc_new_numbers_desc"),
                vec![
                    make::section(Some(&w("calc_new_numbers_label")), numbers),
                    make::section(
                        Some(&w("calc_new_keys_label")),
                        vec![
                            make::choice(
                                &w("calc_new_open_in"),
                                Some(&w("calc_new_open_in_info")),
                                "start_in",
                                opens,
                                Value::Text(s.start_in.clone()),
                            ),
                            make::toggle(
                                &w("calc_new_vibrate"),
                                Some(&w("calc_new_vibrate_info")),
                                "vibrate",
                                s.vibrate,
                                None,
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("calc_new_history_label")),
                        vec![
                            make::toggle(
                                &w("calc_keep_history"),
                                None,
                                "keep_history",
                                s.keep_history,
                                Some(&w("calc_new_keep_line")),
                            ),
                            make::action(
                                &w("calc_clear_history"),
                                None,
                                "clear_history",
                                Some(&unpinned.to_string()),
                                true,
                            ),
                        ],
                    ),
                ],
            ))
        }
        "calc_converter" => {
            let on = s.currency == calc::data::CURRENCY_ON;
            let mut currency = vec![make::toggle(
                &w("calc_currency_rates"),
                Some(&w("calc_currency_rates_info")),
                "currency",
                on,
                None,
            )];
            if on {
                currency.push(make::action(
                    &w("calc_rates_update_now"),
                    None,
                    "rates_update",
                    None,
                    false,
                ));
            }
            currency.push(make::note(&w("calc_rates_credit")));
            let saved = st.saved.data.saved.len();
            let recent = st.saved.data.recent.len();
            Some(make::page(
                "calc_converter",
                &w("calc_mode_converter"),
                &w("calc_new_converter_desc"),
                vec![
                    make::section(Some(&w("calc_new_currency_label")), currency),
                    make::section(
                        Some(&w("calc_new_saved_recent_label")),
                        vec![
                            make::action(
                                &w("calc_clear_saved"),
                                None,
                                "clear_saved",
                                Some(&saved.to_string()),
                                true,
                            ),
                            make::action(
                                &w("calc_clear_recent"),
                                None,
                                "clear_recent",
                                Some(&recent.to_string()),
                                false,
                            ),
                        ],
                    ),
                ],
            ))
        }
        "calc_tools" => {
            let rate = format!(
                "{}%",
                st.marks()
                    .shown(&format(&Num::from_f64(s.gst_rate), None, false))
            );
            let mut money_rows = vec![make::action(
                &w("calc_new_gst_rate"),
                None,
                "edit_gst_rate",
                Some(&rate),
                false,
            )];
            if s.gst_rate != 10.0 {
                money_rows.push(make::action(
                    &w("calc_new_back_to_10"),
                    None,
                    "gst_back",
                    None,
                    false,
                ));
            }
            money_rows.push(make::toggle(
                &w("calc_new_cash_round"),
                None,
                "cash_round",
                s.cash_round,
                Some(&w("calc_new_cash_round_line")),
            ));
            let power = s
                .power_price
                .map(|p| {
                    format!(
                        "{} {}",
                        st.marks().shown(&format(&Num::from_f64(p), None, false)),
                        w("calc_new_power_price_unit")
                    )
                })
                .unwrap_or_else(|| w("calc_new_not_set"));
            let paint = format!(
                "{} {}",
                st.marks()
                    .shown(&format(&Num::from_f64(s.paint_cover), None, false)),
                w("calc_new_paint_cover_unit")
            );
            Some(make::page(
                "calc_tools",
                &w("calc_new_tools"),
                &w("calc_new_tools_desc"),
                vec![
                    make::section(Some(&w("calc_new_money_label")), money_rows),
                    make::section(
                        Some(&w("calc_new_trip_power_label")),
                        vec![
                            make::choice(
                                &w("calc_new_fuel_in"),
                                None,
                                "fuel_cents",
                                vec![
                                    (b(true), w("calc_new_cents_litre")),
                                    (b(false), w("calc_new_dollars_litre")),
                                ],
                                b(s.fuel_cents),
                            ),
                            make::action(
                                &w("calc_new_power_price"),
                                Some(&w("calc_new_power_price_line")),
                                "edit_power_price",
                                Some(&power),
                                false,
                            ),
                        ],
                    ),
                    make::section(
                        Some(&w("calc_new_paint_label")),
                        vec![make::action(
                            &w("calc_new_paint_cover"),
                            Some(&w("calc_new_paint_cover_line")),
                            "edit_paint_cover",
                            Some(&paint),
                            false,
                        )],
                    ),
                    make::section(None, vec![make::note(&w("calc_new_tools_foot"))]),
                ],
            ))
        }
        plenty_ui::settings::ids::BACKUPS => {
            Some(backups::page(&st.saved, st.backup_password, now_ms()))
        }
        _ => None,
    }
}

/// Sets one of Calculator's own settings. False when it isn't one.
fn set_own(st: &mut State, key: &str, v: &Value) -> bool {
    let s = &mut st.saved.settings;
    let on = matches!(v, Value::Bool(true));
    match (key, v) {
        ("degrees", _) => s.degrees = on,
        ("grouping", _) => s.grouping = on,
        ("fractions", _) => s.fractions = on,
        ("mixed", _) => s.mixed = on,
        ("vibrate", _) => s.vibrate = on,
        ("keep_history", _) => s.keep_history = on,
        ("places", Value::Int(p)) => s.places = (*p).clamp(-1, 10),
        ("start_in", Value::Text(t)) => s.start_in = t.clone(),
        ("cash_round", _) => s.cash_round = on,
        ("fuel_cents", _) => s.fuel_cents = on,
        ("currency", _) => {
            s.currency = if on {
                calc::data::CURRENCY_ON
            } else {
                calc::data::CURRENCY_OFF
            }
        }
        _ => return false,
    }
    true
}

fn key(id: &str, label: &str, spoken: &str, kind: i32) -> KeyData {
    KeyData {
        id: id.into(),
        label: label.into(),
        spoken: spoken.into(),
        kind,
    }
}

fn basic_keys(st: &State) -> Vec<KeyData> {
    let d = st.marks().decimal.to_string();
    let n = |x: &str| key(x, x, "", 0);
    vec![
        key("ac", "AC", &w("calc_clear"), 1),
        key("brackets", "( )", &w("calc_brackets"), 1),
        key("pct", "%", &w("calc_percent"), 1),
        key("div", "÷", &w("calc_divide"), 1),
        n("7"),
        n("8"),
        n("9"),
        key("mul", "×", &w("calc_times"), 1),
        n("4"),
        n("5"),
        n("6"),
        key("sub", "−", &w("calc_minus"), 1),
        n("1"),
        n("2"),
        n("3"),
        key("add", "+", &w("calc_plus"), 1),
        n("0"),
        key(
            "point",
            &d,
            &w(if d == "," { "calc_comma" } else { "calc_point" }),
            0,
        ),
        key("del", "", &w("calc_delete"), 0),
        key("eq", "=", &w("calc_equals"), 3),
    ]
}

fn sci_keys(st: &State) -> Vec<KeyData> {
    let two = |id: &str, a: &str, b: &str| key(id, if st.second { b } else { a }, "", 4);
    vec![
        key("2nd", "2nd", &w("calc_second"), 4),
        key(
            "angle",
            if st.degrees() { "Deg" } else { "Rad" },
            &w("calc_angles"),
            4,
        ),
        two("sin", "sin", "sin⁻¹"),
        two("cos", "cos", "cos⁻¹"),
        two("tan", "tan", "tan⁻¹"),
        key("pow", "xʸ", &w("calc_power"), 4),
        two("log", "log", "10ˣ"),
        two("ln", "ln", "eˣ"),
        key("open", "(", "", 4),
        key("close", ")", "", 4),
        two("sqrt", "√", "|x|"),
        key("sq", "x²", &w("calc_squared"), 4),
        key("pi", "π", &w("calc_pi"), 4),
        key("e", "e", &w("calc_e"), 4),
        key("fact", "!", &w("calc_factorial"), 4),
        key("mc", "MC", &w("calc_mc"), 4),
        key("mr", "MR", &w("calc_mr"), 4),
        key("mplus", "M+", &w("calc_m_plus"), 4),
        key("mminus", "M−", &w("calc_m_minus"), 4),
        key("frac", "a/b", &w("calc_fraction_key"), 4),
    ]
}

/// Sideways: the same scientific keys and more (0.20.4's landscape keys).
fn sci_keys_wide(st: &State) -> Vec<KeyData> {
    let mut k = sci_keys(st);
    let memory = k.split_off(15);
    k.extend([
        key("inv", "1/x", &w("calc_inverse"), 4),
        key("abs", "|x|", &w("calc_abs"), 4),
        key("ee", "EE", &w("calc_ee"), 4),
        key("ans", "Ans", &w("calc_ans"), 4),
        key("rand", "Rand", &w("calc_random"), 4),
    ]);
    k.extend(memory);
    k
}

pub(crate) fn why(x: calc::Why) -> String {
    w(match x {
        calc::Why::DivideByZero => "calc_divide_by_zero",
        calc::Why::NotANumber => "calc_not_a_number",
        calc::Why::TooBig => "calc_too_big",
        calc::Why::Incomplete => "calc_incomplete",
    })
}

/// The main screen, from the state (0.20.4's `refresh`).
fn refresh(win: &CalcWindow, st: &State) {
    let mode = st.mode();
    let sci = mode == "scientific";
    win.set_mode_name(calc::modes::of(mode).map_or("Basic", |m| m.name).into());
    win.set_scientific(sci);
    win.set_keep_history(st.saved.settings.keep_history);
    win.set_basic_keys(ModelRc::new(VecModel::from(basic_keys(st))));
    win.set_sci_keys(ModelRc::new(VecModel::from(sci_keys(st))));
    win.set_sci_keys_wide(ModelRc::new(VecModel::from(sci_keys_wide(st))));
    let mut status = Vec::new();
    if sci {
        status.push(w(if st.degrees() {
            "calc_in_degrees"
        } else {
            "calc_in_radians"
        }));
    }
    if let Some(m) = st.saved.data.memory {
        status.push(fill("calc_memory_now", &[&st.show(&Num::from_f64(m))]));
    }
    win.set_status_line(status.join(" · ").into());
    let p = &st.pad;
    let grouped = st.saved.settings.grouping;
    let earlier = match st.saved.data.history.list.first() {
        Some(last) if !p.shown => fill(
            "calc_earlier",
            &[
                &st.marks().shown(&last.sum),
                &st.show(&Num::from_f64(last.answer)),
            ],
        ),
        _ => String::new(),
    };
    win.set_earlier(earlier.into());
    if p.shown {
        win.set_expression(format!("{} =", st.marks().shown(&p.done)).into());
        win.set_expression_quiet(true);
        win.set_result(st.show(&p.answer.unwrap_or(Num::ZERO)).into());
        win.set_result_kind(1);
    } else if let Some(problem) = p.problem {
        win.set_expression(st.marks().shown(&calc::show::show(&p.keys, grouped)).into());
        win.set_expression_quiet(false);
        win.set_result(why(problem).into());
        win.set_result_kind(2);
    } else {
        let e = st.marks().shown(&calc::show::show(&p.keys, grouped));
        win.set_expression_quiet(p.keys.is_empty());
        win.set_expression(if e.is_empty() { "0".into() } else { e.into() });
        win.set_result(
            p.preview(st.degrees())
                .map(|v| format!("= {}", st.show(&v)))
                .unwrap_or_default()
                .into(),
        );
        win.set_result_kind(0);
    }
}

/// What a key does (0.20.4's keys).
fn press(st: &mut State, id: &str) -> Option<String> {
    let deg = st.degrees();
    let grouped = st.saved.settings.grouping;
    st.pad.problem = None;
    let p = &mut st.pad;
    let mut said = None;
    match id {
        d if d.len() == 1 && d.as_bytes().first().is_some_and(u8::is_ascii_digit) => p.digit(d),
        "point" => p.point(),
        "ac" => p.clear_all(),
        "brackets" => p.bracket(),
        "pct" => p.postfix(calc::PCT),
        "div" => p.operator(calc::DIV),
        "mul" => p.operator(calc::MUL),
        "sub" => p.operator(calc::SUB),
        "add" => p.operator(calc::ADD),
        "pow" => p.operator(calc::POW),
        "del" => p.backspace(),
        "open" => p.add(calc::OPEN),
        "close" => p.add(calc::CLOSE),
        "sq" => p.postfix(calc::SQUARE),
        "fact" => p.postfix(calc::FACT),
        "pi" => p.constant(calc::PI_KEY),
        "inv" => p.postfix(calc::INVERSE),
        "abs" => p.function("abs("),
        "ee" => p.exponent(),
        "ans" => p.constant(calc::ANS),
        "rand" => p.constant(calc::RAND),
        "e" => p.constant(calc::E_KEY),
        "sin" | "cos" | "tan" | "log" | "ln" | "sqrt" => {
            let second = st.second;
            let f = match (id, second) {
                ("log", true) => {
                    p.ten_to();
                    ""
                }
                ("ln", true) => "exp(",
                ("sqrt", true) => "abs(",
                ("sqrt", false) => "√(",
                ("sin", true) => "sin⁻¹(",
                ("cos", true) => "cos⁻¹(",
                ("tan", true) => "tan⁻¹(",
                ("sin", false) => "sin(",
                ("cos", false) => "cos(",
                ("tan", false) => "tan(",
                ("log", false) => "log(",
                _ => "ln(",
            };
            if !f.is_empty() {
                p.function(f);
            }
            st.second = false;
        }
        "2nd" => st.second = !st.second,
        "angle" => st.saved.settings.degrees = !st.saved.settings.degrees,
        "mc" => {
            st.saved.data.memory = None;
            said = Some(w("calc_memory_cleared"));
        }
        "mr" => match st.saved.data.memory {
            Some(m) => st.pad.use_number(Num::from_f64(m)),
            None => said = Some(w("calc_memory_empty")),
        },
        "mplus" | "mminus" => match st.pad.current_value(deg) {
            None => said = Some(w("calc_memory_nothing")),
            Some(v) => match memory_add(
                st.saved.data.memory,
                v,
                if id == "mplus" { 1.0 } else { -1.0 },
            ) {
                Some(m) => {
                    st.saved.data.memory = Some(m);
                    said = Some(fill("calc_memory_now", &[&st.show(&Num::from_f64(m))]));
                }
                None => said = Some(w("calc_too_big")),
            },
        },
        "frac" => {
            st.saved.settings.fractions = !st.saved.settings.fractions;
            said = Some(w(if st.saved.settings.fractions {
                "calc_fractions_on"
            } else {
                "calc_fractions_off"
            }));
        }
        "eq" => {
            if let Some(done) = p.equals(deg, grouped) {
                if st.saved.settings.keep_history {
                    let now = now_ms();
                    st.saved.data.history.add(Entry {
                        sum: done.sum,
                        keys: done.keys,
                        answer: done.answer.f64(),
                        at: now,
                        pinned: false,
                    });
                }
            }
        }
        _ => {}
    }
    st.keep();
    said
}

/// Help: Calculator's own questions, then the family's (Plenty Core 0.33.0's HelpScreen), with More help on the web
/// (plentysoftware.org, never GitHub) and Send feedback.
fn open_help(win: &CalcWindow) {
    let own: Vec<(String, String)> = (1..=HELP_QUESTIONS)
        .map(|i| (w(&format!("calc_help_q{i}")), w(&format!("calc_help_a{i}"))))
        .collect();
    let items: Vec<HelpItem> = plenty_ui::help::items(&own)
        .into_iter()
        .map(|(q, a)| HelpItem {
            question: q.into(),
            answer: a.into(),
        })
        .collect();
    win.set_help_items(ModelRc::new(VecModel::from(items)));
    win.set_screen(10);
}

/// How many of Calculator's own questions Help has (`calc_help_q1`…).
const HELP_QUESTIONS: usize = 14;

/// The app's version (About, the settings file).
pub const VERSION: &str = "0.22.0";

/// The privacy round's pieces Calculator shows (Settings › Privacy and security, and what `privacy_round` acts on).
fn pieces() -> plenty_ui::privacy::Pieces {
    plenty_ui::privacy::Pieces {
        lock_exports: true,
        ..plenty_shell::privacy_round::online_pieces(true)
    }
}

/// The privacy round (Plenty Core 0.33.0's `privacy_round`) at the start: offline mode and the proxy for the currency
/// rates, What this app sent, Share privately, plain file names and Lock exports.
fn privacy_start(files: Option<&std::path::Path>, shared: &plenty_ui::shared::Shared) {
    plenty_shell::privacy_round::start(files.map(std::path::Path::to_path_buf), pieces());
    let _ = plenty_shell::privacy_round::apply(shared);
}

/// Fetches the currency rates on another thread (Frankfurter, https only, 2 MB at most); the answer comes back to
/// the window's `rates-arrived` ("" when it couldn't).
fn fetch_rates(win: &CalcWindow) {
    let weak = win.as_weak();
    std::thread::spawn(move || {
        let body = plenty_sync::http::fetch(calc::tools::rates::URL, 2_000_000)
            .ok()
            .and_then(|b| String::from_utf8(b).ok())
            .unwrap_or_default();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(win) = weak.upgrade() {
                win.invoke_rates_arrived(body.into());
            }
        });
    });
}

/// "2026-12-14-0930" for the export file's name, from local milliseconds.
pub(crate) fn export_stamp(local_ms: i64) -> String {
    match jiff::Timestamp::from_millisecond(local_ms).map(|t| t.to_zoned(jiff::tz::TimeZone::UTC)) {
        Ok(z) => format!(
            "{:04}-{:02}-{:02}-{:02}{:02}",
            z.year(),
            z.month(),
            z.day(),
            z.hour(),
            z.minute()
        ),
        Err(_) => "export".into(),
    }
}

/// Does a shared Settings action (`plenty_ui::actions`) through the phone.
fn do_action(
    win: &CalcWindow,
    st: &Rc<RefCell<State>>,
    phone: &dyn Phone,
    d: plenty_ui::actions::Do,
) {
    use plenty_ui::actions::{Do, System};
    match d {
        Do::Open(url) => phone.open_link(&url),
        Do::Copy(text) => {
            phone.copy(&text);
            win.set_message(fill("calc_copied", &[&text]).into());
        }
        Do::System(s) => phone.open_system(match s {
            System::Accessibility => "accessibility",
            System::Notifications => "notifications",
            System::AppDetails => "app",
        }),
        Do::Confirm {
            title,
            body,
            button,
            danger,
            then,
        } => {
            st.borrow_mut().confirming = Some(then);
            win.set_confirm_title(title.into());
            win.set_confirm_body(body.into());
            win.set_confirm_button(button.into());
            win.set_confirm_danger(danger);
            win.set_dialog(5);
        }
        // Help and Send feedback: the app's own pages (Plenty Core 0.33.0's HelpScreen and FeedbackScreen)
        Do::Help => open_help(win),
        Do::Feedback => {
            win.set_feedback_details(phone.feedback_details().into());
            win.set_feedback_from(win.get_screen());
            win.set_screen(11);
        }
        Do::ResetSettings => {
            let mut s = st.borrow_mut();
            // your data stays: history, memory and conversions aren't settings
            s.saved.shared = plenty_ui::shared::Shared::default();
            s.saved.settings = calc::data::Settings::default();
            s.keep();
            apply_theme(win, &s.saved.shared.choices, true, BAR, ACCENT);
            phone.secure_screen(false);
            show_settings(win, &s);
            refresh(win, &s);
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// History's lines: Pinned, then by day; the search finds sums and answers.
fn show_history(win: &CalcWindow, st: &mut State) {
    use plenty_ui::when::{day, group, label, time};
    let now = now_ms();
    let q = st.hist_query.trim().to_lowercase();
    let mut lines = Vec::new();
    let mut index = Vec::new();
    let mut last_label = String::new();
    let shown = st.saved.data.history.shown();
    let list = &st.saved.data.history.list;
    let h24 = st.region().use_24_hour();
    for e in shown {
        let answer = format!("= {}", st.show(&Num::from_f64(e.answer)));
        if !q.is_empty()
            && !e.sum.to_lowercase().contains(&q)
            && !answer.to_lowercase().contains(&q)
        {
            continue;
        }
        let g = group(e.at, now, st.offset);
        let lab = if e.pinned {
            plenty_ui::words::word("plenty_core_pinned").to_string()
        } else {
            label(&g)
        };
        if lab != last_label {
            lines.push(HistLine {
                kind: 0,
                label: lab.clone().into(),
                when: SharedString::new(),
                sum: SharedString::new(),
                answer: SharedString::new(),
                pinned: false,
                index: -1,
                chosen: false,
            });
            last_label = lab;
        }
        let when = if matches!(g, plenty_ui::when::Group::Today) {
            time(e.at, st.offset, h24)
        } else {
            day(e.at, now, st.offset)
        };
        let i = list
            .iter()
            .position(|x| x.sum == e.sum && x.at == e.at)
            .unwrap_or(0);
        index.push(i);
        lines.push(HistLine {
            kind: 1,
            label: SharedString::new(),
            when: when.into(),
            sum: st.marks().shown(&e.sum).into(),
            answer: answer.into(),
            pinned: e.pinned,
            index: (index.len() - 1) as i32,
            chosen: st.chosen.contains(&i),
        });
    }
    st.hist_index = index;
    win.set_hist_empty(
        w(if q.is_empty() {
            "calc_history_empty"
        } else {
            "calc_history_none"
        })
        .into(),
    );
    win.set_hist_footer(w("calc_history_tip").into());
    win.set_hist_lines(ModelRc::new(VecModel::from(lines)));
    // choosing several (Standard §5.3): the bar shows how many, and Pin (or Unpin when all are pinned), Copy, Delete
    st.chosen.retain(|i| *i < list.len());
    win.set_hist_selecting(!st.chosen.is_empty());
    win.set_hist_count(
        plenty_ui::words::fill(
            "plenty_core_selected_count",
            &[&st.chosen.len().to_string()],
        )
        .into(),
    );
    let all_pinned = !st.chosen.is_empty()
        && st
            .chosen
            .iter()
            .all(|i| list.get(*i).is_some_and(|e| e.pinned));
    win.set_hist_pin_label(w(if all_pinned { "calc_unpin" } else { "calc_pin" }).into());
    win.set_hist_copy_label(w("calc_copy_it").into());
    win.set_hist_delete_label(w("calc_delete_sum").into());
    win.set_hist_close_label(plenty_ui::words::word("plenty_core_close").into());
}

/// The tick dialog (Choose what to export or import): which parts there are, ticked to start with.
fn show_pick(win: &CalcWindow, export: bool, data: bool, settings: bool) {
    use plenty_ui::words::{fill, word};
    win.set_pick_title(
        word(if export {
            "plenty_data_choose_export"
        } else {
            "plenty_data_choose_import"
        })
        .into(),
    );
    win.set_pick_intro(
        word(if export {
            "plenty_pick_export_intro"
        } else {
            "plenty_pick_import_intro"
        })
        .into(),
    );
    win.set_pick_main(
        word(if export {
            "plenty_everything_export"
        } else {
            "plenty_everything_import"
        })
        .into(),
    );
    win.set_pick_data_label(fill("plenty_everything_part_data", &["Calculator"]).into());
    win.set_pick_settings_label(word("plenty_everything_part_settings").into());
    win.set_pick_has_data(data);
    win.set_pick_has_settings(settings);
    win.set_pick_data(data);
    win.set_pick_settings(settings);
    win.set_dialog(10);
}

/// The password dialog: the backup password, or protecting a copy (Protect it / No password).
fn ask_password(win: &CalcWindow, copy: bool) {
    use plenty_ui::words::word;
    win.set_pass(Default::default());
    win.set_again(Default::default());
    win.set_pass_problem(Default::default());
    win.set_again_problem(Default::default());
    if copy {
        win.set_w_pass_title(word("plenty_protect_title").into());
        win.set_w_pass_body(word("plenty_protect_body").into());
        // with Lock exports and backups on, a password is needed: Cancel, not Skip
        win.set_w_pass_cancel(
            word(if plenty_shell::privacy_round::lock_exports() {
                "cancel"
            } else {
                "plenty_protect_skip"
            })
            .into(),
        );
    } else {
        win.set_w_pass_title(word("plenty_backup_password").into());
        win.set_w_pass_body(word("plenty_backup_password_info").into());
        win.set_w_pass_cancel(word("cancel").into());
    }
    win.set_dialog(7);
}

/// Transfer's copy (`move_save` to a file, `move_share` through the share sheet), locked when there's a password.
fn take_copy(
    win: &CalcWindow,
    st: &Rc<RefCell<State>>,
    phone: &dyn Phone,
    kind: &str,
    password: Option<&str>,
) {
    let s = st.borrow();
    let stamp = export_stamp(now_ms() + s.offset);
    let day = stamp.get(..10).unwrap_or("export").to_string();
    let Some(plain) = everything::export(&s.saved, &stamp, now_ms()) else {
        return;
    };
    drop(s);
    let mut name = everything::file_name(&day);
    let bytes = match password {
        // Lock exports and backups on (the privacy round): the open age format, which free tools on any computer open
        Some(p) if plenty_shell::privacy_round::lock_exports() => {
            let mut out = Vec::new();
            match plenty_privacy::lock::lock(p, plain.as_slice(), &mut out) {
                Ok(_) => {
                    name = plenty_privacy::lock::locked_name(&name);
                    out
                }
                Err(e) => {
                    win.set_message(e.to_string().into());
                    return;
                }
            }
        }
        Some(p) => match plenty_crypto::locked::lock(p, &plain, plenty_crypto::locked::ROUNDS) {
            Ok(b) => {
                name.push_str(".locked");
                b
            }
            Err(_) => {
                win.set_message(plenty_ui::words::word("plenty_move_failed").into());
                return;
            }
        },
        None => plain,
    };
    if kind == "move_share" {
        if let Err(e) = phone.share_file(&name, &bytes) {
            win.set_message(e.into());
        }
    } else {
        let w3 = win.as_weak();
        phone.save_file(
            &name,
            bytes,
            Box::new(move |ok| {
                let _ = slint::invoke_from_event_loop(move || {
                    if let (Some(win), true) = (w3.upgrade(), ok) {
                        win.set_message(w("calc_new_saved_file").into());
                    }
                });
            }),
        );
    }
}

/// A file brought in (Import, a backup): what it held goes in, and what happened is said.
fn bring_in(win: &CalcWindow, st: &Rc<RefCell<State>>, bytes: &[u8]) {
    let mut s = st.borrow_mut();
    let said = everything::import(&mut s, bytes);
    s.keep();
    apply_theme(win, &s.saved.shared.choices, true, BAR, ACCENT);
    show_settings(win, &s);
    win.set_message(said.into());
}

fn show_settings(win: &CalcWindow, st: &State) {
    let cx = st.ctx();
    let page = st.nav.page(&st.saved.shared, &cx, &|id| own_page(st, id));
    win.set_settings_title(page.title.clone().into());
    win.set_settings_header(
        if st.nav.query.trim().is_empty() {
            if st.nav.stack.is_empty() {
                w("calc_short_name")
            } else {
                page.title.clone()
            }
        } else {
            String::new()
        }
        .into(),
    );
    win.set_settings_line(page.description.clone().into());
    // the header card's icon (Plenty Core 0.11.0): the app's own on the main page, the row's icon on the others
    let icon = st
        .nav
        .header_icon(&st.saved.shared, &cx, &|id| own_page(st, id));
    let (img, has, is_app) = settings_header_icon(&icon, APP_ICON);
    win.set_settings_header_icon(img);
    win.set_settings_has_header_icon(has);
    win.set_settings_header_is_app(is_app);
    win.set_settings_sections(settings_sections(&page));
}

/// The app's own icon, for the Settings main page's header card.
const APP_ICON: &[u8] = include_bytes!("../../../docs/icon.svg");

fn show_picker(win: &CalcWindow, st: &State) {
    use plenty_ui::picker::{view, Group, Line, Mode};
    let groups: Vec<Group> = calc::modes::GROUPS
        .iter()
        .map(|g| Group {
            label: (*g).into(),
            modes: calc::modes::MODES
                .iter()
                .filter(|m| m.group == *g)
                .map(|m| Mode::new(m.id, m.name, &m.words.split(' ').collect::<Vec<_>>()))
                .collect(),
        })
        .collect();
    let v = view(&groups, &st.saved.recent_modes, st.mode(), &st.picker_query);
    let icon_for = |id: &str| -> slint::Image {
        let svg: &[u8] = match id {
            "basic" => include_bytes!("../ui/icons/calc.svg"),
            "scientific" => include_bytes!("../ui/icons/sci.svg"),
            "converter" => include_bytes!("../ui/icons/convert.svg"),
            "gst" | "pay" => include_bytes!("../ui/icons/gst.svg"),
            "percent" => include_bytes!("../ui/icons/percent.svg"),
            "split" => include_bytes!("../ui/icons/split.svg"),
            "dates" | "time" => include_bytes!("../ui/icons/date.svg"),
            "loan" => include_bytes!("../ui/icons/loan.svg"),
            "unit_price" => include_bytes!("../ui/icons/tag.svg"),
            "fuel" | "power" | "speed" => include_bytes!("../ui/icons/fuel.svg"),
            _ => include_bytes!("../ui/icons/bases.svg"),
        };
        slint::Image::load_from_svg_data(svg).unwrap_or_default()
    };
    let tile = |(id, name, on): &(String, String, bool)| PickerTile {
        id: id.clone().into(),
        name: name.clone().into(),
        icon: icon_for(id),
        on: *on,
        detail: "".into(),
    };
    let empty = PickerTile {
        id: "".into(),
        name: "".into(),
        icon: slint::Image::default(),
        on: false,
        detail: "".into(),
    };
    let lines: Vec<PickerLine> = v
        .lines
        .iter()
        .map(|l| match l {
            Line::Label(s) => PickerLine {
                label: s.clone().into(),
                left: empty.clone(),
                right: empty.clone(),
                two: false,
            },
            Line::Row(ms) => PickerLine {
                label: "".into(),
                left: ms.first().map(tile).unwrap_or(empty.clone()),
                right: ms.get(1).map(tile).unwrap_or(empty.clone()),
                two: ms.len() > 1,
            },
        })
        .collect();
    let recent: Vec<PickerChip> = v
        .recent
        .into_iter()
        .map(|(id, name)| PickerChip {
            id: id.into(),
            name: name.into(),
        })
        .collect();
    win.set_mp_lines(ModelRc::new(VecModel::from(lines)));
    win.set_mp_recent(ModelRc::new(VecModel::from(recent)));
    win.set_mp_nothing(v.nothing);
}

fn menu(win: &CalcWindow, items: &[(String, bool)], which: i32) {
    let m: Vec<MenuItem> = items
        .iter()
        .map(|(t, danger)| MenuItem {
            title: t.clone().into(),
            line: SharedString::new(),
            ticked: false,
            danger: *danger,
        })
        .collect();
    win.set_menu_items(ModelRc::new(VecModel::from(m)));
    win.set_menu(which);
}

/// Runs the app in `win`. `files`: the app's files folder (None on a computer); `offset`: the phone's time offset.
pub fn run(win: &CalcWindow, files: Option<PathBuf>, offset: i64, phone: Rc<dyn Phone>) {
    let saved = files.as_deref().map(store::load).unwrap_or_default();
    let mut pad = Pad::default();
    pad.keys = saved.own.keys.clone();
    pad.answer = Some(Num::from_f64(saved.own.ans));
    let first = !saved.first_done;
    privacy_start(files.as_deref(), &saved.shared);
    let st = Rc::new(RefCell::new(State {
        genuine: phone.genuine(),
        saved,
        pad,
        second: false,
        nav: Nav::default(),
        hist_query: String::new(),
        hist_index: vec![],
        held: None,
        files,
        offset,
        picker_query: String::new(),
        confirming: None,
        ss_back: 0,
        editing: None,
        conv_choosing: None,
        backup_password: phone.has_backup_password(),
        locked_file: None,
        country: phone.country(),
        pass_for: None,
        picking: None,
        chosen: vec![],
    }));
    {
        let mut s = st.borrow_mut();
        // Open in: where it was left, or a mode
        let start = s.saved.settings.start_in.clone();
        if start != "last" && calc::modes::is_mode(&start) {
            s.saved.own.mode = start;
        }
        if let Some(place) = phone.opened_at() {
            if calc::modes::is_mode(&place) {
                s.saved.own.mode = place;
            }
        }
    }
    let apply = {
        let w = win.as_weak();
        let st = st.clone();
        move || {
            if let Some(win) = w.upgrade() {
                let s = st.borrow();
                apply_theme(&win, &s.saved.shared.choices, true, BAR, ACCENT);
                win.set_long_messages(s.saved.shared.choices.long_messages);
                refresh(&win, &s);
            }
        }
    };
    apply();
    // words on screen
    win.set_w_history(w("calc_history").into());
    win.set_w_search_sums(w("calc_history_search").into());
    win.set_w_clear_history(w("calc_clear_history").into());
    win.set_w_clear_history_sure(w("calc_clear_history_sure").into());
    win.set_w_clear(w("calc_clear").into());
    win.set_w_switch_to(plenty_ui::words::word("plenty_core_switch_to").into());
    win.set_w_change_mode(w("calc_change_mode").into());
    win.set_w_nothing_matches(plenty_ui::words::word("plenty_core_nothing_matches").into());
    win.set_w_pinned(plenty_ui::words::word("plenty_core_pinned").into());
    // Blocked for privacy's words
    win.set_ss_title(plenty_ui::words::word("plenty_core_screenshots_blocked_title").into());
    win.set_ss_body(fill("plenty_core_screenshots_blocked_body", &[&w("app_name")]).into());
    win.set_ss_question(fill("plenty_core_screenshots_allow_title", &[&w("app_name")]).into());
    win.set_ss_question_body(plenty_ui::words::word("plenty_core_screenshots_allow_body").into());
    win.set_ss_allow(plenty_ui::words::word("plenty_core_screenshots_allow").into());
    win.set_ss_keep_off(plenty_ui::words::word("plenty_core_screenshots_keep_off").into());
    phone.watch_screenshots();
    // first open (one screen)
    let fo = plenty_ui::first_open::one_screen(&w("app_name"), &w("calc_new_promise"));
    win.set_fo_title(fo.title.into());
    win.set_fo_body(fo.body.into());
    win.set_fo_tagline(fo.tagline.into());
    win.set_fo_main(fo.main.into());
    win.set_fo_second(fo.second.into());
    win.set_fo_link(fo.link.into());
    let home = {
        let s = st.borrow();
        if s.mode() == "converter" {
            conv::show(win, &s);
            7
        } else if tools_ui::BUILT.contains(&s.mode()) {
            tools_ui::show(win, &s);
            6
        } else {
            0
        }
    };
    win.set_home(home);
    win.set_screen(if first { 2 } else { home });
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_fo_start(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.saved.first_done = true;
                s.keep();
                win.set_screen(0);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_fo_backup(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.saved.first_done = true;
                s.keep();
                win.set_screen(0);
                // a backup or Export everything file, chosen now, comes in as Import brings it
                let w3 = win.as_weak();
                phone.open_file(Box::new(move |bytes| {
                    let Some(bytes) = bytes else { return };
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(win) = w3.upgrade() {
                            use base64::Engine;
                            win.invoke_everything_in(
                                base64::engine::general_purpose::STANDARD
                                    .encode(&bytes)
                                    .into(),
                            );
                        }
                    });
                }));
            }
        });
    }
    {
        let phone = phone.clone();
        win.on_fo_link_pressed(move || phone.open_link(plenty_ui::first_open::PRIVACY_URL));
    }
    // keys
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_key(move |id| {
            let Some(win) = w2.upgrade() else { return };
            let said = {
                let mut s = st.borrow_mut();
                if s.saved.settings.vibrate {
                    phone.tick();
                }
                press(&mut s, &id)
            };
            if let Some(m) = said {
                win.set_message(m.into());
            }
            refresh(&win, &st.borrow());
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_key_held(move |id| {
            let Some(win) = w2.upgrade() else { return };
            if id == "del" {
                let mut s = st.borrow_mut();
                s.pad.clear_all();
                s.keep();
            }
            refresh(&win, &st.borrow());
        });
    }
    // the display's menu: Copy answer, Paste, Show as fractions or decimals
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_display_held(move || {
            let Some(win) = w2.upgrade() else { return };
            if win.get_menu() != 0 {
                return;
            }
            let s = st.borrow();
            menu(
                &win,
                &[
                    (w("calc_copy"), false),
                    (w("calc_paste"), false),
                    (w("calc_convert_this"), false),
                    (
                        w(if s.saved.settings.fractions {
                            "calc_show_decimals"
                        } else {
                            "calc_show_fractions"
                        }),
                        false,
                    ),
                ],
                1,
            );
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_menu_picked(move |i| {
            let Some(win) = w2.upgrade() else { return };
            let which = win.get_menu();
            win.set_menu(0);
            let mut s = st.borrow_mut();
            let deg = s.degrees();
            match (which, i) {
                (1, 0) => {
                    if let Some(v) = s.pad.current_value(deg) {
                        let text = s
                            .marks()
                            .shown(&format(&v, s.saved.settings.places_or_none(), false))
                            .replace('−', "-");
                        phone.copy(&text);
                        win.set_message(fill("calc_copied", &[&text]).into());
                    }
                }
                (1, 1) => {
                    let pasted = phone.paste().map(|t| s.marks().to_plain(&t));
                    match s.pad.paste(calc::paste::from_text(pasted.as_deref())) {
                        Ok(()) => s.keep(),
                        Err(calc::paste::Pasted::TooLong) => {
                            win.set_message(w("calc_paste_too_long").into())
                        }
                        Err(_) => win.set_message(w("calc_paste_not_a_sum").into()),
                    }
                }
                (1, 2) => {
                    // Convert this: the number on screen into the converter's From box
                    if let Some(v) = s.pad.current_value(deg) {
                        let text = calc::show::format(&v, None, false).replace('−', "-");
                        let text = text.trim_start_matches('-').to_string();
                        let neg = v.is_negative();
                        s.saved.own.fields.insert(
                            "conv_input".into(),
                            if neg { format!("−{text}") } else { text },
                        );
                        s.saved
                            .own
                            .fields
                            .insert("conv_active".into(), "from".into());
                        let old = s.mode().to_string();
                        plenty_ui::picker::used(&mut s.saved.recent_modes, &old, 8);
                        s.saved.own.mode = "converter".into();
                        s.keep();
                        conv::show(&win, &s);
                        win.set_home(7);
                        win.set_screen(7);
                    }
                }
                (1, 3) => {
                    s.saved.settings.fractions = !s.saved.settings.fractions;
                    s.keep();
                }
                (2, 0) => win.set_dialog(2),
                (3, 0) => {
                    if let Some(e) = s
                        .held
                        .and_then(|h| s.saved.data.history.list.get(h).cloned())
                    {
                        s.saved.data.history.pin(&e, !e.pinned);
                        s.keep();
                    }
                }
                (3, 1) => {
                    if let Some(e) = s
                        .held
                        .and_then(|h| s.saved.data.history.list.get(h).cloned())
                    {
                        let text = s.show(&Num::from_f64(e.answer));
                        phone.copy(&text);
                        win.set_message(fill("calc_copied", &[&text]).into());
                    }
                }
                (3, 2) => {
                    if let Some(e) = s
                        .held
                        .and_then(|h| s.saved.data.history.list.get(h).cloned())
                    {
                        let gone = s.saved.data.history.delete(&e);
                        let data =
                            serde_json::Value::Array(gone.iter().map(Entry::to_json).collect())
                                .to_string();
                        let line = format!(
                            "{} = {}",
                            s.marks().shown(&e.sum),
                            s.show(&Num::from_f64(e.answer))
                        );
                        to_bin(
                            &mut s,
                            plenty_store::takeover::BinEntry {
                                id: format!("sum-{}", now_ms()),
                                kind: calc::data::BIN_SUM.into(),
                                title: line,
                                detail: w("calc_bin_sum"),
                                at: now_ms(),
                                data,
                            },
                        );
                        s.keep();
                    }
                }
                (_, 100) => {
                    // Clear history (the dialog's Clear): to the bin, pinned sums stay
                    let gone = s.saved.data.history.clear(false);
                    if !gone.is_empty() {
                        let data =
                            serde_json::Value::Array(gone.iter().map(Entry::to_json).collect())
                                .to_string();
                        to_bin(
                            &mut s,
                            plenty_store::takeover::BinEntry {
                                id: format!("history-{}", now_ms()),
                                kind: calc::data::BIN_HISTORY.into(),
                                title: count("calc_bin_history", gone.len()),
                                detail: w("calc_bin_history_detail"),
                                at: now_ms(),
                                data,
                            },
                        );
                        s.keep();
                        win.set_message(w("calc_history_cleared").into());
                    }
                }
                _ => {}
            }
            if win.get_screen() == 4 {
                show_history(&win, &mut s);
            }
            if win.get_screen() == 1 {
                show_settings(&win, &s);
            }
            drop(s);
            refresh(&win, &st.borrow());
        });
    }
    // History
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_open_history(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.hist_query.clear();
                show_history(&win, &mut s);
                win.set_screen(4);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_hist_searched(move |q| {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.hist_query = q.to_string();
                show_history(&win, &mut s);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_hist_used(move |i| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let at = usize::try_from(i)
                .ok()
                .and_then(|i| s.hist_index.get(i).copied());
            if !s.chosen.is_empty() {
                // choosing: a tap adds or takes away
                if let Some(h) = at {
                    if let Some(p) = s.chosen.iter().position(|c| *c == h) {
                        s.chosen.remove(p);
                    } else {
                        s.chosen.push(h);
                    }
                }
                show_history(&win, &mut s);
                return;
            }
            if let Some(e) = at.and_then(|h| s.saved.data.history.list.get(h).cloned()) {
                s.pad.use_number(Num::from_f64(e.answer));
                s.keep();
                win.set_screen(0);
            }
            drop(s);
            refresh(&win, &st.borrow());
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_hist_held(move |i| {
            let Some(win) = w2.upgrade() else { return };
            if win.get_menu() != 0 {
                return;
            }
            // hold: start choosing, with this one (the handover: as every list does)
            let mut s = st.borrow_mut();
            if let Some(h) = usize::try_from(i)
                .ok()
                .and_then(|i| s.hist_index.get(i).copied())
            {
                if !s.chosen.contains(&h) {
                    s.chosen.push(h);
                }
            }
            show_history(&win, &mut s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_hist_chosen_do(move |what| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let picked: Vec<Entry> = s
                .chosen
                .iter()
                .filter_map(|i| s.saved.data.history.list.get(*i).cloned())
                .collect();
            match what.as_str() {
                "pin" => {
                    let all = picked.iter().all(|e| e.pinned);
                    for e in &picked {
                        s.saved.data.history.pin(e, !all);
                    }
                }
                "copy" => {
                    let text = picked
                        .iter()
                        .map(|e| s.show(&Num::from_f64(e.answer)))
                        .collect::<Vec<_>>()
                        .join("\n");
                    phone.copy(&text);
                    win.set_message(fill("calc_copied", &[&text]).into());
                }
                "delete" => {
                    for e in &picked {
                        let gone = s.saved.data.history.delete(e);
                        let data =
                            serde_json::Value::Array(gone.iter().map(Entry::to_json).collect())
                                .to_string();
                        let line = format!(
                            "{} = {}",
                            s.marks().shown(&e.sum),
                            s.show(&Num::from_f64(e.answer))
                        );
                        to_bin(
                            &mut s,
                            plenty_store::takeover::BinEntry {
                                id: format!("sum-{}-{}", now_ms(), e.at),
                                kind: calc::data::BIN_SUM.into(),
                                title: line,
                                detail: w("calc_bin_sum"),
                                at: now_ms(),
                                data,
                            },
                        );
                    }
                }
                _ => {}
            }
            // done (or closed): choosing ends
            s.chosen.clear();
            s.keep();
            show_history(&win, &mut s);
        });
    }
    {
        let w2 = win.as_weak();
        win.on_hist_more(move || {
            if let Some(win) = w2.upgrade() {
                menu(&win, &[(w("calc_clear_history"), true)], 2);
            }
        });
    }
    // Switch to
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_open_switcher(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.picker_query.clear();
                show_picker(&win, &s);
                win.set_screen(3);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_mp_searched(move |q| {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.picker_query = q.to_string();
                show_picker(&win, &s);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_mp_picked(move |id| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let id = id.to_string();
            if id == "basic"
                || id == "scientific"
                || id == "converter"
                || tools_ui::BUILT.contains(&id.as_str())
            {
                let old = s.mode().to_string();
                plenty_ui::picker::used(&mut s.saved.recent_modes, &old, 8);
                s.saved.own.mode = id;
                s.keep();
            } else {
                win.set_message(w("calc_new_coming").into());
            }
            let home = if s.mode() == "converter" {
                conv::show(&win, &s);
                7
            } else if tools_ui::BUILT.contains(&s.mode()) {
                tools_ui::show(&win, &s);
                6
            } else {
                0
            };
            win.set_home(home);
            win.set_screen(home);
            drop(s);
            refresh(&win, &st.borrow());
        });
    }
    // a tool's boxes, chips, steppers and answers
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_tool_edited(move |key, text| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            tools_ui::edited(&mut s, &key, &text);
            s.keep();
            tools_ui::refresh(&win, &s, &key);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_tool_chip(move |key, value| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            // an empty key only redraws (after a date is picked); Unit price's add and remove have their own
            if !key.is_empty() {
                if !tools_ui::item_chip(&mut s, &key, &value)
                    && !new_tools_ui::week_chip(&mut s, &key, &value)
                {
                    s.saved
                        .own
                        .fields
                        .insert(key.to_string(), value.to_string());
                }
                s.keep();
            }
            tools_ui::show(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_tool_date_held(move |key| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            if new_tools_ui::week_held(&mut s, &key) {
                s.keep();
                tools_ui::show(&win, &s);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_tool_step(move |key, by| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let (min, max, default) = tools_ui::step_limits(&key);
            let now = s
                .saved
                .own
                .fields
                .get(key.as_str())
                .and_then(|v| v.parse::<i32>().ok())
                .unwrap_or(default);
            s.saved
                .own
                .fields
                .insert(key.to_string(), (now + by).clamp(min, max).to_string());
            s.keep();
            tools_ui::show(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_tool_copied(move |c, r| {
            let Some(win) = w2.upgrade() else { return };
            let s = st.borrow();
            let cards = tools_ui::cards(&s, s.mode());
            let value = usize::try_from(c)
                .ok()
                .and_then(|c| cards.get(c))
                .and_then(|card| {
                    slint::Model::row_data(&card.answers, usize::try_from(r).unwrap_or(0))
                });
            if let Some(a) = value.filter(|a| a.value != "—") {
                phone.copy(&a.value);
                win.set_message(fill("calc_copied", &[&a.value]).into());
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_tool_date(move |key| {
            // Time maths' Start and Finish: Android's time picker
            if key.starts_with("time_") {
                let now = new_tools_ui::time_of(&st.borrow(), &key);
                let w3 = w2.clone();
                let key = key.to_string();
                phone.pick_time(
                    now,
                    Box::new(move |got| {
                        let Some((h, m)) = got else { return };
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(win) = w3.upgrade() {
                                win.invoke_tool_edited(key.into(), format!("{h}:{m:02}").into());
                                win.invoke_tool_chip("".into(), "".into());
                            }
                        });
                    }),
                );
                return;
            }
            let now = tools_ui::date_of(&st.borrow(), &key);
            let w3 = w2.clone();
            let key = key.to_string();
            let st2 = st.clone();
            // the answer comes on another thread: back to the screen's own
            let st_ptr = std::sync::Arc::new(std::sync::Mutex::new(Some(key)));
            let _ = st2;
            phone.pick_date(
                now,
                Box::new(move |got| {
                    let Some((y, m, d)) = got else { return };
                    let key = st_ptr.lock().ok().and_then(|mut k| k.take());
                    let w4 = w3.clone();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let (Some(win), Some(key)) = (w4.upgrade(), key) {
                            win.invoke_tool_edited(
                                key.into(),
                                format!("{y:04}-{m:02}-{d:02}").into(),
                            );
                            win.invoke_tool_chip("".into(), "".into());
                        }
                    });
                }),
            );
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_edited_number(move |text| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let v = s.marks().number(&text);
            match s.editing.take().as_deref() {
                Some("edit_gst_rate") => {
                    if let Some(v) = v.filter(|v| (0.0..=100.0).contains(v)) {
                        s.saved.settings.gst_rate = v;
                    }
                }
                Some("edit_power_price") => {
                    s.saved.settings.power_price = v.filter(|v| *v > 0.0 && *v < 10_000.0)
                }
                Some("edit_paint_cover") => {
                    if let Some(v) = v.filter(|v| *v > 0.0 && *v <= 100.0) {
                        s.saved.settings.paint_cover = v;
                    }
                }
                _ => {}
            }
            s.keep();
            show_settings(&win, &s);
        });
    }
    win.set_w_currency_off(w("calc_currency_off_title").into());
    win.set_w_currency_off_text(w("calc_currency_off_text").into());
    win.set_w_turn_on(w("calc_turn_on").into());
    win.set_w_keep_off(w("calc_keep_off").into());
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_currency_answer(move |on| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            if on {
                s.saved.settings.currency = calc::data::CURRENCY_ON;
                if conv::need_rates(&s, now_ms()) {
                    win.set_message(w("calc_rates_getting").into());
                    fetch_rates(&win);
                }
            } else {
                s.saved.settings.currency = calc::data::CURRENCY_OFF;
                s.saved
                    .own
                    .fields
                    .insert("conv_group".into(), "length".into());
            }
            s.keep();
            conv::show(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_rates_arrived(move |body| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            match calc::tools::rates::parse(&body) {
                Some(p) => {
                    s.saved.rates = Some((p.rates, p.date, now_ms()));
                    s.keep();
                    win.set_message(w("calc_rates_updated").into());
                }
                None => win.set_message(w("calc_rates_failed_short").into()),
            }
            if win.get_screen() == 7 {
                conv::show(&win, &s);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_imported(move |text| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let said = match s.saved.data.import(text.as_bytes()) {
                calc::data::Imported::Added(n) => count("calc_imported", n),
                calc::data::Imported::Nothing => w("calc_import_nothing"),
                calc::data::Imported::Extras => w("calc_import_extras"),
                calc::data::Imported::TooBig => w("calc_import_too_big"),
                calc::data::Imported::NotHistory => w("calc_not_history"),
            };
            s.keep();
            win.set_message(said.into());
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_everything_in(move |b64| {
            let Some(win) = w2.upgrade() else { return };
            use base64::Engine;
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) else {
                return;
            };
            if plenty_crypto::locked::is_locked(&bytes) {
                // a locked backup: its password first
                st.borrow_mut().locked_file = Some(bytes);
                win.set_unlock_pass(Default::default());
                win.set_unlock_problem(Default::default());
                win.set_dialog(8);
                return;
            }
            bring_in(&win, &st, &bytes);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_unlock_done(move |pass| {
            let Some(win) = w2.upgrade() else { return };
            let Some(file) = st.borrow().locked_file.clone() else {
                return;
            };
            match plenty_crypto::locked::unlock(&file, &pass) {
                Ok(plain) => {
                    st.borrow_mut().locked_file = None;
                    win.set_unlock_pass(Default::default());
                    win.set_dialog(0);
                    bring_in(&win, &st, &plain);
                }
                Err(_) => {
                    win.set_unlock_problem(plenty_ui::words::word("plenty_protect_wrong").into())
                }
            }
        });
    }
    // the converter
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_conv_pick(move |which| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let (title, opts, at) = conv::options(&s, &which);
            s.conv_choosing = Some((
                which.to_string(),
                opts.iter().map(|(v, _)| v.clone()).collect(),
            ));
            win.set_choice_title(title.into());
            win.set_choice_index(at as i32);
            win.set_choice_options(ModelRc::new(VecModel::from(
                opts.into_iter()
                    .map(|(_, n)| SharedString::from(n))
                    .collect::<Vec<_>>(),
            )));
            win.set_dialog(1);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_conv_activate(move |side| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let now_to = side == 1;
            let was_to = s
                .saved
                .own
                .fields
                .get("conv_active")
                .is_some_and(|a| a == "to");
            if now_to != was_to {
                s.saved.own.fields.insert(
                    "conv_active".into(),
                    if now_to { "to" } else { "from" }.into(),
                );
                s.saved
                    .own
                    .fields
                    .insert("conv_input".into(), String::new());
                s.keep();
            }
            conv::show(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_conv_key(move |id| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            if s.saved.settings.vibrate {
                phone.tick();
            }
            if let Some(text) = conv::press(&mut s, &id) {
                phone.copy(&text.replace('−', "-"));
                win.set_message(fill("calc_copied", &[&text]).into());
            }
            s.keep();
            conv::show(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_conv_chip(move |key, value| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            if let Some(m) = conv::chip(&mut s, &key, &value) {
                win.set_message(m.into());
            }
            s.keep();
            conv::show(&win, &s);
        });
    }
    // Settings
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_open_settings(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.nav = Nav::default();
                show_settings(&win, &s);
                win.set_screen(1);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_settings_back(move || {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                if s.nav.back() {
                    show_settings(&win, &s);
                } else {
                    win.set_screen(win.get_home());
                }
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_settings_searched(move |q| {
            if let Some(win) = w2.upgrade() {
                let mut s = st.borrow_mut();
                s.nav.query = q.to_string();
                show_settings(&win, &s);
            }
        });
    }
    let set_value = {
        let st = st.clone();
        let apply = apply.clone();
        let phone = phone.clone();
        let w_set = win.as_weak();
        move |key: &str, v: &Value| {
            if key == "plenty_backup_password" {
                if matches!(v, Value::Bool(true)) {
                    if let Some(win) = w_set.upgrade() {
                        st.borrow_mut().pass_for = None;
                        ask_password(&win, false);
                    }
                } else {
                    let ok = phone.set_backup_password(None).is_ok();
                    st.borrow_mut().backup_password = !ok && phone.has_backup_password();
                }
                apply();
                return;
            }
            if key == "unlock_timeout_duration_ms" {
                if let Value::Int(ms) = v {
                    let mut s = st.borrow_mut();
                    s.saved.lock.after_ms = (*ms).max(0);
                    s.keep();
                }
                apply();
                return;
            }
            if key == "keep" {
                if let Value::Int(n) = v {
                    let mut s = st.borrow_mut();
                    backups::set_keep(&mut s.saved, *n);
                    s.keep();
                }
                apply();
                return;
            }
            if key == "every" {
                if let Value::Text(e) = v {
                    let mut s = st.borrow_mut();
                    backups::set_every(&mut s.saved, e);
                    s.keep();
                    if e != "OFF" {
                        phone.schedule_backups();
                    }
                }
                apply();
                return;
            }
            {
                let mut s = st.borrow_mut();
                if !s.saved.shared.set(key, v) {
                    set_own(&mut s, key, v);
                }
                s.keep();
                if [
                    "plenty_offline",
                    "plenty_proxy",
                    "plenty_share_privately",
                    "plenty_plain_names",
                    "plenty_lock_exports",
                ]
                .contains(&key)
                {
                    if let Some(problem) = plenty_shell::privacy_round::apply(&s.saved.shared) {
                        if let Some(win) = w_set.upgrade() {
                            win.set_message(problem.into());
                        }
                    }
                }
                if key == "plenty_secure_screen" {
                    phone.secure_screen(s.saved.shared.hide_screens);
                }
            }
            apply();
        }
    };
    {
        let set_value = set_value.clone();
        let w2 = win.as_weak();
        let st2 = st.clone();
        wire_colour(win, move |key, colour| {
            set_value(key, &Value::Int(i64::from(colour)));
            if let Some(win) = w2.upgrade() {
                show_settings(&win, &st2.borrow());
            }
        });
    }
    if st.borrow().saved.shared.hide_screens {
        phone.secure_screen(true);
    }
    // Help's More help on the web, and Send feedback's Email it and Report on GitHub (Plenty Core 0.33.0)
    {
        let st = st.clone();
        let phone = phone.clone();
        win.on_help_web(move || {
            let app = st.borrow().ctx().app;
            if let Some(plenty_ui::actions::Do::Open(url)) =
                plenty_ui::actions::action("help_web", &app, &phone.android())
            {
                phone.open_link(&url);
            }
        });
    }
    {
        let st = st.clone();
        let phone = phone.clone();
        let w2 = win.as_weak();
        win.on_feedback_send(move |email, message, details| {
            let app = st.borrow().ctx().app;
            let form = plenty_ui::feedback::Form::new(&app, &phone.feedback_details());
            let link = if email {
                form.email(message.as_str(), details)
            } else {
                form.github(message.as_str(), details)
            };
            match link {
                Some(l) => phone.open_link(&l),
                None => {
                    if let Some(win) = w2.upgrade() {
                        win.set_message(w("plenty_core_feedback_empty").into());
                    }
                }
            }
        });
    }
    // Choose what to export or import: the file picked, then the ticks
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_pick_in(move |b64| {
            let Some(win) = w2.upgrade() else { return };
            use base64::Engine;
            let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.as_bytes()) else {
                return;
            };
            match everything::holds(&bytes) {
                Some((d, s)) if d || s => {
                    st.borrow_mut().picking = Some(Some(bytes));
                    show_pick(&win, false, d, s);
                }
                // a locked file, or the app's own history file: as Import brings it
                _ => win.invoke_everything_in(b64),
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_pick_done(move |data, settings| {
            let Some(win) = w2.upgrade() else { return };
            if !data && !settings {
                win.set_message(plenty_ui::words::word("plenty_pick_nothing").into());
                return;
            }
            win.set_dialog(0);
            let picking = st.borrow_mut().picking.take();
            match picking {
                Some(Some(file)) => {
                    let mut s = st.borrow_mut();
                    let said = everything::import_parts(&mut s, &file, data, settings);
                    s.keep();
                    apply_theme(&win, &s.saved.shared.choices, true, BAR, ACCENT);
                    show_settings(&win, &s);
                    win.set_message(said.into());
                }
                Some(None) => {
                    let s = st.borrow();
                    let stamp = export_stamp(now_ms() + s.offset);
                    let day = stamp.get(..10).unwrap_or("export").to_string();
                    let Some(bytes) =
                        everything::export_parts(&s.saved, &stamp, now_ms(), data, settings)
                    else {
                        return;
                    };
                    drop(s);
                    let w3 = win.as_weak();
                    phone.save_file(
                        &everything::file_name(&day),
                        bytes,
                        Box::new(move |ok| {
                            let _ = slint::invoke_from_event_loop(move || {
                                if let (Some(win), true) = (w3.upgrade(), ok) {
                                    win.set_message(w("calc_new_saved_file").into());
                                }
                            });
                        }),
                    );
                }
                None => {}
            }
        });
    }
    // App lock: the lock screen's answers, the clock as the app is left and comes back, and locked at start
    {
        let st_get = st.clone();
        let st_put = st.clone();
        let w2 = win.as_weak();
        let phone2 = phone.clone();
        wire_lock(
            win,
            move || st_get.borrow().saved.lock.clone(),
            move |lock, outcome| {
                let mut s = st_put.borrow_mut();
                s.saved.lock = lock;
                s.keep();
                if let Some(win) = w2.upgrade() {
                    if let Some(plenty_ui::lock::Outcome::On(said)) = outcome {
                        win.set_message(said.as_str().into());
                    }
                    if win.get_screen() == 1 {
                        show_settings(&win, &s);
                    }
                }
            },
            move |then| phone2.ask_fingerprint(Box::new(move |a| then(a == 1))),
        );
    }
    {
        let w2 = win.as_weak();
        let st_life = st.clone();
        let phone_life = phone.clone();
        LIFE.with(|l| {
            *l.borrow_mut() = Some(Box::new(move |back| {
                let Some(win) = w2.upgrade() else { return };
                let now = now_ms();
                // the tile, a shortcut or the widget while the app was already open: open the mode it asks for
                if back && phone_life.took_new_intent() {
                    let place = phone_life.opened_at().filter(|p| calc::modes::is_mode(p));
                    if let Some(place) = place {
                        let mut s = st_life.borrow_mut();
                        s.saved.own.mode = place;
                        s.keep();
                        let home = if s.mode() == "converter" {
                            conv::show(&win, &s);
                            7
                        } else if tools_ui::BUILT.contains(&s.mode()) {
                            tools_ui::show(&win, &s);
                            6
                        } else {
                            0
                        };
                        win.set_home(home);
                        win.set_screen(home);
                        drop(s);
                        refresh(&win, &st_life.borrow());
                    }
                }
                let mut s = st_life.borrow_mut();
                if back {
                    if !win.get_lock_shown() && s.saved.lock.locks(now) {
                        let lock = s.saved.lock.clone();
                        drop(s);
                        open_lock(&win, plenty_ui::lock::Purpose::Open, &lock);
                    }
                } else if !win.get_lock_shown() {
                    s.saved.lock.left(now);
                    s.keep();
                }
            }));
        });
        let lock = st.borrow().saved.lock.clone();
        if lock.locks(now_ms()) {
            open_lock(win, plenty_ui::lock::Purpose::Open, &lock);
        }
    }
    // Backups: the password typed twice, and the folder picked
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_password_skipped(move || {
            let Some(win) = w2.upgrade() else { return };
            win.set_dialog(0);
            let pass_for = st.borrow_mut().pass_for.take();
            // Lock exports and backups is on: no password, no copy
            if let Some(kind) = pass_for.filter(|_| !plenty_shell::privacy_round::lock_exports()) {
                // No password: the copy goes as it is
                take_copy(&win, &st, phone.as_ref(), &kind, None);
            }
        });
    }
    {
        use plenty_ui::words::word;
        win.set_w_pass_label(word("plenty_protect_password").into());
        win.set_w_again_label(word("plenty_protect_again").into());
        win.set_w_pass_set(word("plenty_protect_lock").into());
        win.set_w_unlock_title(word("plenty_protect_open_title").into());
        win.set_w_unlock_body(
            plenty_ui::words::fill("plenty_protect_open_body", &["this backup"]).into(),
        );
        win.set_w_unlock_open(word("plenty_protect_open").into());
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_password_done(move |pass, again| {
            let Some(win) = w2.upgrade() else { return };
            match plenty_ui::protect::check(&pass, &again) {
                Err(plenty_ui::protect::Problem::Pass(e)) => {
                    win.set_pass_problem(e.into());
                    win.set_again_problem(Default::default());
                }
                Err(plenty_ui::protect::Problem::Again(e)) => {
                    win.set_pass_problem(Default::default());
                    win.set_again_problem(e.into());
                }
                Ok(()) => {
                    let pass_for = st.borrow_mut().pass_for.take();
                    if let Some(kind) = pass_for {
                        win.set_pass(Default::default());
                        win.set_again(Default::default());
                        win.set_dialog(0);
                        take_copy(&win, &st, phone.as_ref(), &kind, Some(pass.as_str()));
                        return;
                    }
                    let set = phone.set_backup_password(Some(pass.as_str()));
                    win.set_pass(Default::default());
                    win.set_again(Default::default());
                    win.set_dialog(0);
                    if let Err(e) = set {
                        win.set_message(e.into());
                    }
                    let mut s = st.borrow_mut();
                    s.backup_password = phone.has_backup_password();
                    show_settings(&win, &s);
                }
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_backup_folder_picked(move |tree| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            backups::set_tree(&mut s.saved, &tree);
            s.keep();
            if backups::every(&s.saved) != "OFF" {
                phone.schedule_backups();
            }
            show_settings(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_confirmed(move || {
            let Some(win) = w2.upgrade() else { return };
            let then = st.borrow_mut().confirming.take();
            if then.as_deref() == Some(BIN_OFF) {
                let mut s = st.borrow_mut();
                s.saved.shared.use_bin = false;
                s.keep();
                show_bin(&win, &s);
                return;
            }
            let app = st.borrow().ctx().app;
            if let Some(d) =
                then.and_then(|t| plenty_ui::actions::action(&t, &app, &phone.android()))
            {
                do_action(&win, &st, phone.as_ref(), d);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let set_value = set_value.clone();
        let phone = phone.clone();
        win.on_settings_tapped(move |sec, r| {
            let Some(win) = w2.upgrade() else { return };
            let tapped = {
                let mut s = st.borrow_mut();
                let cx = s.ctx();
                let row = {
                    let s2 = &*s;
                    s2.nav.row(
                        &s2.saved.shared,
                        &cx,
                        &|id| own_page(s2, id),
                        sec as usize,
                        r as usize,
                    )
                };
                match row {
                    // Transfer between devices' buttons and What's stored (Plenty Core 0.32.0): answered as before
                    Some(row) => match s.nav.tap(&row) {
                        Tapped::Move(m) => Tapped::Action(m.id().to_string()),
                        t => t,
                    },
                    None => Tapped::Nothing,
                }
            };
            match tapped {
                Tapped::Open(url) => phone.open_link(&url),
                Tapped::Move(_) => {}
                // no Plenty Connect in Calculator, so never a Join Plenty Connect row
                Tapped::Join => {}
                Tapped::Opened => {
                    // phones before Android 14 don't say when a screenshot is tried: ask once here instead
                    let s = st.borrow();
                    if s.nav.stack.last().map(String::as_str) == Some(plenty_ui::settings::ids::PRIVACY)
                        && s.saved.shared.ask_about_screenshots()
                        && !phone.can_notice_screenshots()
                    {
                        drop(s);
                        st.borrow_mut().ss_back = 1;
                        win.set_screen(9);
                    }
                }
                Tapped::Choose {
                    title,
                    options,
                    chosen,
                } => {
                    win.set_choice_title(title.into());
                    win.set_choice_index(chosen as i32);
                    win.set_choice_options(ModelRc::new(VecModel::from(
                        options
                            .into_iter()
                            .map(SharedString::from)
                            .collect::<Vec<_>>(),
                    )));
                    win.set_dialog(1);
                }
                Tapped::Set(k, v) => set_value(&k, &v),
                Tapped::Action(id) => match id.as_str() {
                    "clear_history" => win.set_dialog(2),
                    "edit_gst_rate" | "edit_power_price" | "edit_paint_cover" => {
                        let s = st.borrow();
                        let (title, now) = match id.as_str() {
                            "edit_gst_rate" => {
                                (w("calc_new_gst_rate"), Some(s.saved.settings.gst_rate))
                            }
                            "edit_power_price" => {
                                (w("calc_new_power_price"), s.saved.settings.power_price)
                            }
                            _ => (
                                w("calc_new_paint_cover"),
                                Some(s.saved.settings.paint_cover),
                            ),
                        };
                        win.set_edit_title(title.clone().into());
                        win.set_edit_label(title.into());
                        win.set_edit_text(
                            now.map(|v| s.marks().shown(&format(&Num::from_f64(v), None, false)))
                                .unwrap_or_default()
                                .into(),
                        );
                        drop(s);
                        st.borrow_mut().editing = Some(id.clone());
                        win.set_dialog(3);
                    }
                    "gst_back" => {
                        let mut s = st.borrow_mut();
                        s.saved.settings.gst_rate = 10.0;
                        s.keep();
                    }
                    "clear_saved" => {
                        let mut s = st.borrow_mut();
                        let gone = std::mem::take(&mut s.saved.data.saved);
                        if !gone.is_empty() {
                            let data = serde_json::Value::from(gone.clone()).to_string();
                            to_bin(&mut s, plenty_store::takeover::BinEntry {
                                id: format!("saved-{}", now_ms()),
                                kind: calc::data::BIN_SAVED.into(),
                                title: count("calc_bin_saved", gone.len()),
                                detail: w("calc_clear_saved"),
                                at: now_ms(),
                                data,
                            });
                        }
                        s.keep();
                    }
                    "move_nearby" => {
                        use plenty_ui::words::{fill, word};
                        let Some((host, package)) = phone.nearby() else {
                            win.set_message(word("plenty_move_no_wifi").into());
                            return;
                        };
                        let s = st.borrow();
                        let stamp = export_stamp(now_ms() + s.offset);
                        let Some(bytes) = everything::export(&s.saved, &stamp, now_ms()) else { return };
                        drop(s);
                        match plenty_backup::lan::send(&host, &package, "Plenty Calculator", bytes) {
                            Ok((offer, sender)) => {
                                if let Some((wd, ht, px)) = plenty_ui::qr::rgba(&offer.link(), 6) {
                                    let buf = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(&px, wd, ht);
                                    win.set_qr(slint::Image::from_rgba8(buf));
                                }
                                win.set_qr_title(word("plenty_move_nearby").into());
                                win.set_qr_label(word("plenty_move_nearby_qr").into());
                                win.set_qr_hint(fill("plenty_move_nearby_hint", &["Plenty Calculator"]).into());
                                win.set_qr_done(word("plenty_done").into());
                                win.set_dialog(9);
                                let w3 = win.as_weak();
                                std::thread::spawn(move || {
                                    let sent = sender.join().unwrap_or(false);
                                    let _ = slint::invoke_from_event_loop(move || {
                                        if let Some(win) = w3.upgrade() {
                                            if win.get_dialog() == 9 {
                                                win.set_dialog(0);
                                            }
                                            if sent {
                                                win.set_message(word("plenty_move_nearby_done").into());
                                            }
                                        }
                                    });
                                });
                            }
                            Err(_) => win.set_message(word("plenty_move_no_wifi").into()),
                        }
                    }
                    "move_scan" => {
                        use plenty_ui::words::word;
                        let w3 = win.as_weak();
                        let package = phone.nearby().map(|(_, p)| p).unwrap_or_default();
                        phone.scan_code(
                            word("plenty_scan_receive_prompt"),
                            Box::new(move |code| {
                                let Some(code) = code else { return };
                                let w_said = w3.clone();
                                let said = move |s: String| {
                                    let w4 = w_said.clone();
                                    let _ = slint::invoke_from_event_loop(move || {
                                        if let Some(win) = w4.upgrade() {
                                            win.set_message(s.into());
                                        }
                                    });
                                };
                                let Some(offer) = plenty_backup::lan::Offer::parse(&code) else {
                                    said(word("plenty_move_not_understood").to_string());
                                    return;
                                };
                                if !offer.app.is_empty() && offer.app.trim_end_matches(".debug") != package.trim_end_matches(".debug") {
                                    let who = if offer.name.is_empty() { offer.app.clone() } else { offer.name.clone() };
                                    said(plenty_ui::words::fill("plenty_move_other_app", &[&who]));
                                    return;
                                }
                                let w4 = w3.clone();
                                let said2 = said.clone();
                                std::thread::spawn(move || {
                                    let said = said2;
                                    let mut got = Vec::new();
                                    match plenty_backup::lan::receive(&offer, &mut got) {
                                        Ok(()) => {
                                            let _ = slint::invoke_from_event_loop(move || {
                                                if let Some(win) = w4.upgrade() {
                                                    use base64::Engine;
                                                    win.invoke_everything_in(base64::engine::general_purpose::STANDARD.encode(&got).into());
                                                }
                                            });
                                        }
                                        Err(e) => said(e.to_string()),
                                    }
                                });
                            }),
                        );
                    }
                    "move_share" | "move_save" => {
                        // Transfer's copy asks first whether to protect it with a password (as 0.20.4)
                        st.borrow_mut().pass_for = Some(id.to_string());
                        ask_password(&win, true);
                    }
                    "choose_export" => {
                        st.borrow_mut().picking = Some(None);
                        show_pick(&win, true, true, true);
                    }
                    "choose_import" => {
                        // the file first, then what comes back from it
                        let w3 = win.as_weak();
                        phone.open_file(Box::new(move |bytes| {
                            let Some(bytes) = bytes else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    use base64::Engine;
                                    win.invoke_pick_in(base64::engine::general_purpose::STANDARD.encode(&bytes).into());
                                }
                            });
                        }));
                    }
                    "move_from_file" => {
                        let w3 = win.as_weak();
                        phone.open_file(Box::new(move |bytes| {
                            let Some(bytes) = bytes else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    use base64::Engine;
                                    win.invoke_everything_in(
                                        base64::engine::general_purpose::STANDARD
                                            .encode(&bytes)
                                            .into(),
                                    );
                                }
                            });
                        }));
                    }
                    "whats_stored" => {
                        let s = st.borrow();
                        win.set_confirm_title(plenty_ui::words::word("plenty_whats_stored").into());
                        win.set_confirm_body(everything::whats_stored(&s).into());
                        win.set_confirm_button("OK".into());
                        win.set_confirm_danger(false);
                        win.set_dialog(5);
                    }
                    "app_lock" => {
                        let lock = st.borrow().saved.lock.clone();
                        let purpose = if lock.on {
                            plenty_ui::lock::Purpose::TurnOff
                        } else {
                            plenty_ui::lock::Purpose::TurnOn
                        };
                        open_lock(&win, purpose, &lock);
                    }
                    "backup_folder" => {
                        let w3 = win.as_weak();
                        phone.pick_folder(Box::new(move |tree| {
                            let Some(tree) = tree else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_backup_folder_picked(tree.into());
                                }
                            });
                        }));
                    }
                    "backup_now" => {
                        let mut s = st.borrow_mut();
                        if backups::tree(&s.saved).is_none() {
                            win.set_message(
                                plenty_ui::words::word("plenty_core_backups_no_folder").into(),
                            );
                            return;
                        }
                        let now = now_ms();
                        let local = export_stamp(now + s.offset);
                        let made = match backups::tree(&s.saved) {
                            None => {
                                Err(plenty_ui::words::word("plenty_backups_nowhere").to_string())
                            }
                            Some(tree) => match backups::export(&s.saved, &local, now) {
                                Some((bytes, name)) => {
                                    phone.backup(&tree, &bytes, &name, &local, backups::keep(&s.saved))
                                }
                                None => {
                                    Err(plenty_ui::words::word("plenty_move_failed").to_string())
                                }
                            },
                        };
                        backups::note(&mut s.saved, &made, now);
                        s.keep();
                        win.set_message(
                            match &made {
                                Ok(_) => plenty_ui::words::word("plenty_backups_done").to_string(),
                                Err(e) => e.clone(),
                            }
                            .into(),
                        );
                        show_settings(&win, &s);
                    }
                    "calc_export" => {
                        let s = st.borrow();
                        let stamp = export_stamp(now_ms() + s.offset);
                        let bytes = s.saved.data.export().into_bytes();
                        let w3 = win.as_weak();
                        phone.save_file(
                            &calc::data::Data::file_name(&stamp),
                            bytes,
                            Box::new(move |ok| {
                                let _ = slint::invoke_from_event_loop(move || {
                                    if let (Some(win), true) = (w3.upgrade(), ok) {
                                        win.set_message(w("calc_new_saved_file").into());
                                    }
                                });
                            }),
                        );
                    }
                    "calc_import" => {
                        let w3 = win.as_weak();
                        phone.open_file(Box::new(move |bytes| {
                            let Some(bytes) = bytes else { return };
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(win) = w3.upgrade() {
                                    win.invoke_imported(
                                        String::from_utf8_lossy(&bytes).to_string().into(),
                                    );
                                }
                            });
                        }));
                    }
                    "rates_update" => {
                        win.set_message(w("calc_rates_updating").into());
                        fetch_rates(&win);
                    }
                    plenty_ui::privacy::CLEAR_SENT => {
                        let _ = plenty_shell::privacy_round::action(&id);
                    }
                    "clear_recent" => {
                        let mut s = st.borrow_mut();
                        s.saved.data.recent.clear();
                        s.keep();
                    }
                    "bin" => {
                        show_bin(&win, &st.borrow());
                        win.set_screen(5);
                    }
                    "plenty_help" => open_help(&win),
                    other => {
                        let app = st.borrow().ctx().app;
                        match plenty_ui::actions::action(other, &app, &phone.android()) {
                            Some(d) => do_action(&win, &st, phone.as_ref(), d),
                            None => win.set_message(w("calc_new_coming").into()),
                        }
                    }
                },
                Tapped::Colour => {
                    let s = st.borrow();
                    let cx = s.ctx();
                    let row = s.nav.row(
                        &s.saved.shared,
                        &cx,
                        &|id| own_page(&s, id),
                        sec as usize,
                        r as usize,
                    );
                    if let Some(plenty_ui::settings::Row::Colour {
                        title,
                        key,
                        palette,
                        chosen,
                        ..
                    }) = row
                    {
                        open_colour(&win, &title, key, &palette, chosen);
                    }
                }
                Tapped::Nothing => {}
            }
            show_settings(&win, &st.borrow());
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let set_value = set_value.clone();
        win.on_settings_toggled(move |sec, r, _on| {
            let Some(win) = w2.upgrade() else { return };
            let tapped = {
                let mut s = st.borrow_mut();
                let cx = s.ctx();
                let row = {
                    let s2 = &*s;
                    s2.nav.row(
                        &s2.saved.shared,
                        &cx,
                        &|id| own_page(s2, id),
                        sec as usize,
                        r as usize,
                    )
                };
                row.map(|row| s.nav.tap(&row))
            };
            if let Some(Tapped::Set(k, v)) = tapped {
                set_value(&k, &v);
            }
            show_settings(&win, &st.borrow());
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let set_value = set_value.clone();
        win.on_chose(move |i| {
            let Some(win) = w2.upgrade() else { return };
            let conv = st.borrow_mut().conv_choosing.take();
            if let Some((which, ids)) = conv {
                let mut s = st.borrow_mut();
                if let Some(v) = usize::try_from(i).ok().and_then(|i| ids.get(i)) {
                    conv::chose(&mut s, &which, v);
                    s.keep();
                    if which == "group" && v == calc::units::CURRENCY {
                        if s.saved.settings.currency != calc::data::CURRENCY_ON {
                            // currency asks first (handover §7.3)
                            win.set_dialog(4);
                        } else if conv::need_rates(&s, now_ms()) {
                            win.set_message(w("calc_rates_getting").into());
                            fetch_rates(&win);
                        }
                    }
                }
                conv::show(&win, &s);
                return;
            }
            let picked = st.borrow_mut().nav.chose(usize::try_from(i).ok());
            if let Some((k, v)) = picked {
                set_value(&k, &v);
            }
            show_settings(&win, &st.borrow());
        });
    }
    // the recycle bin
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_bin_restored(move |i| {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            let i = usize::try_from(i).unwrap_or(usize::MAX);
            if i < s.saved.bin.len() {
                let e = s.saved.bin.remove(i);
                if e.kind == calc::data::BIN_SUM || e.kind == calc::data::BIN_HISTORY {
                    s.saved.data.history.put_back(&e.data);
                } else if e.kind == calc::data::BIN_SAVED {
                    if let Ok(back) = serde_json::from_str::<Vec<String>>(&e.data) {
                        for c in back.into_iter().filter(|c| calc::data::is_conversion(c)) {
                            if !s.saved.data.saved.contains(&c) {
                                s.saved.data.saved.push(c);
                            }
                        }
                        s.saved.data.saved.truncate(calc::data::MAX_SAVED);
                    }
                }
                s.keep();
            }
            show_bin(&win, &s);
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_bin_emptied(move || {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.saved.bin.clear();
            s.keep();
            show_bin(&win, &s);
        });
    }
    // the bin's switch (turning it off asks once) and Export the bin (Plenty Core 0.11.0)
    {
        let w2 = win.as_weak();
        let st = st.clone();
        win.on_bin_use_toggled(move |on| {
            let Some(win) = w2.upgrade() else { return };
            if on {
                let mut s = st.borrow_mut();
                s.saved.shared.use_bin = true;
                s.keep();
                show_bin(&win, &s);
            } else {
                let (title, body, button, _) = plenty_ui::bin::turn_off();
                st.borrow_mut().confirming = Some(BIN_OFF.into());
                win.set_confirm_title(title.into());
                win.set_confirm_body(body.into());
                win.set_confirm_button(button.into());
                win.set_confirm_danger(true);
                win.set_dialog(5);
                // the switch goes back on until the question is answered
                win.set_bin_use(true);
            }
        });
    }
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_bin_export(move || {
            let s = st.borrow();
            let entries: Vec<serde_json::Value> = s
                .saved
                .bin
                .iter()
                .map(|e| {
                    serde_json::json!({"id": e.id, "kind": e.kind, "title": e.title, "detail": e.detail, "at": e.at, "data": e.data})
                })
                .collect();
            let bytes = serde_json::to_vec_pretty(&serde_json::json!({"app": "calculator", "bin": entries}))
                .unwrap_or_default();
            let day = export_stamp(now_ms() + s.offset);
            let name = fill("calc_bin_export_name", &[day.get(..10).unwrap_or(&day)]);
            let w3 = w2.clone();
            phone.save_file(
                &name,
                bytes,
                Box::new(move |ok| {
                    let _ = slint::invoke_from_event_loop(move || {
                        if let (Some(win), true) = (w3.upgrade(), ok) {
                            win.set_message(w("calc_new_saved_file").into());
                        }
                    });
                }),
            );
        });
    }
    // Blocked for privacy (Plenty Core 0.11.0): after a screenshot was tried, asked once
    {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        win.on_check_screenshot(move || {
            let Some(win) = w2.upgrade() else { return };
            if !st.borrow().saved.shared.ask_about_screenshots() || !phone.screenshot_tried() {
                return;
            }
            st.borrow_mut().ss_back = win.get_screen();
            win.set_screen(9);
        });
    }
    for allow in [true, false] {
        let w2 = win.as_weak();
        let st = st.clone();
        let phone = phone.clone();
        let answer = move || {
            let Some(win) = w2.upgrade() else { return };
            let mut s = st.borrow_mut();
            s.saved.shared.answer_screenshots(allow);
            s.keep();
            phone.secure_screen(s.saved.shared.hide_screens);
            win.set_screen(s.ss_back);
            if s.ss_back == 1 {
                show_settings(&win, &s);
            }
        };
        if allow {
            win.on_ss_allowed(answer);
        } else {
            win.on_ss_kept_off(answer);
        }
    }
}

/// The Confirm that turns the recycle bin off.
const BIN_OFF: &str = "calc_bin_off";

/// Something deleted goes to the bin, or straight away when the person turned the bin off (Plenty Core 0.11.0).
fn to_bin(s: &mut State, e: plenty_store::takeover::BinEntry) {
    if s.saved.shared.use_bin {
        s.saved.bin.push(e);
    }
}

fn show_bin(win: &CalcWindow, st: &State) {
    let now = now_ms();
    let items: Vec<BinItem> = st
        .saved
        .bin
        .iter()
        .filter(|e| now - e.at < store::BIN_DAYS * 86_400_000)
        .map(|e| BinItem {
            title: e.title.clone().into(),
            line: e.detail.clone().into(),
        })
        .collect();
    win.set_bin_items(ModelRc::new(VecModel::from(items)));
    let bw = plenty_ui::bin::words();
    win.set_bin_title(bw.title.into());
    win.set_bin_explain(bw.explain.into());
    win.set_bin_nothing(bw.nothing.into());
    win.set_bin_empty_label(bw.empty.into());
    win.set_bin_restore(bw.restore.into());
    win.set_bin_use(st.saved.shared.use_bin);
    win.set_bin_use_label(bw.use_label.into());
    win.set_bin_use_info(bw.use_info.into());
    win.set_bin_export_label(bw.export.into());
}

/// What the app needs from the phone (the shell on Android; nothing on a computer).
pub trait Phone {
    /// Where the app was asked to open (a shortcut, the widget, the tile).
    fn opened_at(&self) -> Option<String>;
    /// Is this app genuine? (Some(true): signed with the Plenty app key alone; None when the phone didn't say.)
    fn genuine(&self) -> Option<bool> {
        None
    }
    /// Send feedback's details: the app's version, Android's and the phone's model, as the form shows them.
    fn feedback_details(&self) -> String {
        String::new()
    }
    /// A new intent reached the open screen (the tile, a shortcut or the widget while the app is open: Plenty Core
    /// 0.16.0's `took_new_intent`), so where it asks to open is read again.
    fn took_new_intent(&self) -> bool {
        false
    }
    /// Opens a web page.
    fn open_link(&self, url: &str);
    /// Copies text.
    fn copy(&self, text: &str);
    /// What's been copied.
    fn paste(&self) -> Option<String>;
    /// A small tap you can feel.
    fn tick(&self);
    /// Android's date picker, open on `now`; `then` gets the date picked (on another thread), or None.
    fn pick_date(
        &self,
        now: (i32, u32, u32),
        then: Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>,
    );
    /// Android's time picker, open on `now` (hour, minute); `then` gets the time picked (on another thread), or None.
    fn pick_time(&self, now: (u32, u32), then: Box<dyn FnOnce(Option<(u32, u32)>) + Send>);
    /// Opens one of Android's own settings pages ("accessibility", "notifications", "app").
    fn open_system(&self, page: &str);
    /// Hide from screenshots on or off.
    fn secure_screen(&self, on: bool);
    /// Starts noticing screenshot tries (Android 14 and newer).
    fn watch_screenshots(&self);
    /// Whether a screenshot was tried since last asked.
    fn screenshot_tried(&self) -> bool;
    /// Whether this phone says when a screenshot is tried.
    fn can_notice_screenshots(&self) -> bool;
    /// The phone's Android version ("14").
    fn android(&self) -> String;
    /// Saves `bytes` as a file the person names and places; `then` says whether it was saved.
    fn save_file(&self, name: &str, bytes: Vec<u8>, then: Box<dyn FnOnce(bool) + Send>);
    /// Opens a file the person picks; `then` gets its bytes.
    fn open_file(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>);
    /// Android's folder picker (Backups): the folder's address, kept across restarts.
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>);
    /// One backup into the folder `tree` (locked with the backup password when set, the newest `keep` kept): its
    /// name, or the problem in plain words.
    fn backup(
        &self,
        tree: &str,
        export: &[u8],
        export_name: &str,
        local: &str,
        keep: usize,
    ) -> Result<String, String>;
    /// Whether a backup password is set.
    fn has_backup_password(&self) -> bool;
    /// Sets the backup password, or forgets it.
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String>;
    /// Asks Android to wake the app daily to see whether a backup is due.
    fn schedule_backups(&self);
    /// The phone's region ("AU"), from its language setting.
    fn country(&self) -> String;
    /// This phone's Wi-Fi address and the app's package name (Send to a phone nearby).
    fn nearby(&self) -> Option<(String, String)>;
    /// Android's QR scanner over the camera (Scan another phone's code): the code's text.
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>);
    /// Hands a file to Android's share sheet (Share a copy); the problem in plain words if it can't.
    fn share_file(&self, name: &str, bytes: &[u8]) -> Result<(), String>;
    /// Android's fingerprint prompt (App lock): 1 recognised, 0 not, -1 none set up or not on this phone.
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>);
}

#[cfg(target_os = "android")]
mod android;
