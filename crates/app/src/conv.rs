//! The converter (0.20.4's `ConverterScreen.kt`; docs/REWRITE.md, "The converter"): a group, From and To units, its
//! own keypad typing into the active side, swap, saved and recent conversions. Fields kept as 0.20.4's.

use calc::units::{self, Group};
use calc::Num;

use crate::words::{fill, w};
use crate::{KeyData, State, ToolChip};
use slint::{ModelRc, VecModel};

fn field(st: &State, key: &str, default: &str) -> String {
    st.saved
        .own
        .fields
        .get(key)
        .cloned()
        .unwrap_or_else(|| default.to_string())
}

fn set(st: &mut State, key: &str, v: &str) {
    st.saved.own.fields.insert(key.into(), v.into());
}

/// The group on screen (Length to start with); Currency once it's on and the rates are here.
pub fn group(st: &State) -> Group {
    let id = field(st, "conv_group", "length");
    if id == units::CURRENCY {
        if let Some((rates, _, _)) = &st.saved.rates {
            let mine =
                plenty_ui::region::Region::new(st.saved.shared.region.clone(), "AU", None, None)
                    .currency();
            let from = if rates.contains_key(&mine) {
                mine
            } else {
                "EUR".to_string()
            };
            let to = if from == "USD" { "EUR" } else { "USD" };
            let mut g = units::currency(rates, plenty_ui::region::currency_name, &from, to);
            g.name = w("calc_currency");
            return g;
        }
    }
    units::group(&id).unwrap_or_else(|| {
        units::groups().into_iter().next().unwrap_or(Group {
            id: "length".into(),
            name: "Length".into(),
            units: vec![],
            from: "cm".into(),
            to: "in".into(),
        })
    })
}

/// Whether the rates need fetching: none yet, or older than 6 hours (0.20.4).
pub fn need_rates(st: &State, now: i64) -> bool {
    st.saved
        .rates
        .as_ref()
        .is_none_or(|(_, _, at)| now - at > 6 * 3_600_000)
}

fn from_id(st: &State, g: &Group) -> String {
    let id = field(st, &format!("conv_from_{}", g.id), &g.from);
    if g.unit(&id).is_some() {
        id
    } else {
        g.from.clone()
    }
}

fn to_id(st: &State, g: &Group) -> String {
    let id = field(st, &format!("conv_to_{}", g.id), &g.to);
    if g.unit(&id).is_some() {
        id
    } else {
        g.to.clone()
    }
}

/// The typed number, and the other side worked out from it.
fn values(st: &State) -> (String, String) {
    let g = group(st);
    let input = field(st, "conv_input", "");
    let active_from = field(st, "conv_active", "from") != "to";
    let (f, t) = (from_id(st, &g), to_id(st, &g));
    let (Some(fu), Some(tu)) = (g.unit(&f), g.unit(&t)) else {
        return (input, String::new());
    };
    let typed = input.replace('−', "-").parse::<f64>().ok();
    let other = typed
        .map(|v| {
            if active_from {
                units::convert(v, fu, tu)
            } else {
                units::convert(v, tu, fu)
            }
        })
        .filter(|v| v.is_finite())
        .map(|v| {
            st.marks().shown(&calc::show::format(
                &Num::from_f64(v),
                st.saved.settings.places_or_none(),
                st.saved.settings.grouping,
            ))
        })
        .unwrap_or_default();
    let shown_input = if input.is_empty() {
        "0".to_string()
    } else {
        st.marks().shown(&input)
    };
    if active_from {
        (shown_input, other)
    } else {
        (other, shown_input)
    }
}

fn unit_name(g: &Group, id: &str) -> String {
    g.unit(id)
        .map(|u| format!("{} ({})", u.name, u.symbol))
        .unwrap_or_default()
}

/// The conversion as kept in saved and recent: "length|cm|in".
fn this(st: &State) -> String {
    let g = group(st);
    format!("{}|{}|{}", g.id, from_id(st, &g), to_id(st, &g))
}

fn keys(st: &State) -> Vec<KeyData> {
    let d = st.marks().decimal.to_string();
    let k = |id: &str, label: &str, spoken: &str, kind: i32| KeyData {
        id: id.into(),
        label: label.into(),
        spoken: spoken.into(),
        kind,
    };
    vec![
        k("7", "7", "", 0),
        k("8", "8", "", 0),
        k("9", "9", "", 0),
        k("del", "", &w("calc_delete"), 1),
        k("4", "4", "", 0),
        k("5", "5", "", 0),
        k("6", "6", "", 0),
        k("ac", "AC", &w("calc_clear"), 1),
        k("1", "1", "", 0),
        k("2", "2", "", 0),
        k("3", "3", "", 0),
        k("copy", &w("calc_copy_it"), &w("calc_copy_result"), 1),
        k("pm", "±", &w("calc_plus_minus"), 1),
        k("0", "0", "", 0),
        k(
            "point",
            &d,
            &w(if d == "," { "calc_comma" } else { "calc_point" }),
            0,
        ),
        k("swap", "⇄", &w("calc_swap"), 3),
    ]
}

fn chips(st: &State) -> Vec<ToolChip> {
    let now = this(st);
    let saved = st.saved.data.saved.contains(&now);
    let label = |c: &str| -> String {
        let p: Vec<&str> = c.split('|').collect();
        let g = p.first().and_then(|g| units::group(g));
        match (g, p.get(1), p.get(2)) {
            (Some(g), Some(f), Some(t)) => format!(
                "{} → {}",
                g.unit(f).map_or(*f, |u| u.symbol.as_str()),
                g.unit(t).map_or(*t, |u| u.symbol.as_str())
            ),
            _ => c.to_string(),
        }
    };
    let mut out = vec![ToolChip {
        key: "save".into(),
        value: now.clone().into(),
        label: w(if saved {
            "calc_new_saved_chip"
        } else {
            "calc_save_conversion"
        })
        .into(),
        on: saved,
    }];
    for c in st
        .saved
        .data
        .saved
        .iter()
        .chain(st.saved.data.recent.iter())
        .filter(|c| **c != now)
        .take(4)
    {
        out.push(ToolChip {
            key: "use".into(),
            value: c.clone().into(),
            label: label(c).into(),
            on: false,
        });
    }
    out
}

/// Puts the converter on screen.
pub fn show(win: &crate::CalcWindow, st: &State) {
    let g = group(st);
    let (from_v, to_v) = values(st);
    win.set_mode_name(w("calc_mode_converter").into());
    win.set_conv_group(g.name.clone().into());
    win.set_conv_from_name(unit_name(&g, &from_id(st, &g)).into());
    win.set_conv_to_name(unit_name(&g, &to_id(st, &g)).into());
    win.set_conv_from_value(from_v.into());
    win.set_conv_to_value(to_v.into());
    win.set_conv_active(if field(st, "conv_active", "from") == "to" {
        1
    } else {
        0
    });
    win.set_conv_keys(ModelRc::new(VecModel::from(keys(st))));
    win.set_conv_chips(ModelRc::new(VecModel::from(chips(st))));
    win.set_w_convert_from(w("calc_convert_from").into());
    win.set_w_convert_to(w("calc_convert_to").into());
}

/// A key. Gives text to copy for Copy.
pub fn press(st: &mut State, id: &str) -> Option<String> {
    let mut input = field(st, "conv_input", "");
    match id {
        d if d.len() == 1 && d.as_bytes().first().is_some_and(u8::is_ascii_digit) => {
            if input == "0" {
                input.clear();
            }
            if input.chars().count() < 24 {
                input.push_str(d);
            }
        }
        "point" => {
            if !input.contains('.') {
                input = if input.is_empty() || input == "−" {
                    format!("{input}0.")
                } else {
                    format!("{input}.")
                };
            }
        }
        "del" => {
            input.pop();
            if input == "−" {
                input.clear();
            }
        }
        "ac" => input.clear(),
        "pm" => {
            input = input
                .strip_prefix('−')
                .map(str::to_string)
                .unwrap_or_else(|| format!("−{input}"))
        }
        "swap" => {
            let g = group(st);
            let (f, t) = (from_id(st, &g), to_id(st, &g));
            set(st, &format!("conv_from_{}", g.id), &t);
            set(st, &format!("conv_to_{}", g.id), &f);
            return None;
        }
        "copy" => {
            let (f, t) = values(st);
            let other = if field(st, "conv_active", "from") == "to" {
                f
            } else {
                t
            };
            return (!other.is_empty()).then_some(other);
        }
        _ => {}
    }
    set(st, "conv_input", &input);
    None
}

/// What the choice list offers for "group", "from" or "to": the values and their names.
pub fn options(st: &State, which: &str) -> (String, Vec<(String, String)>, usize) {
    let g = group(st);
    match which {
        "group" => {
            let mut all: Vec<(String, String)> = units::groups()
                .into_iter()
                .map(|g| (g.id, g.name))
                .collect();
            all.push((units::CURRENCY.into(), w("calc_currency")));
            let at = all.iter().position(|(id, _)| *id == g.id).unwrap_or(0);
            (w("calc_mode_converter"), all, at)
        }
        _ => {
            let now = if which == "from" {
                from_id(st, &g)
            } else {
                to_id(st, &g)
            };
            let all: Vec<(String, String)> = g
                .units
                .iter()
                .map(|u| (u.id.clone(), format!("{} ({})", u.name, u.symbol)))
                .collect();
            let at = all.iter().position(|(id, _)| *id == now).unwrap_or(0);
            (
                w(if which == "from" {
                    "calc_convert_from"
                } else {
                    "calc_convert_to"
                }),
                all,
                at,
            )
        }
    }
}

/// The choice made: a group, or a unit. The conversion goes to Recent.
pub fn chose(st: &mut State, which: &str, value: &str) {
    let g = group(st);
    match which {
        "group" => {
            // a new group starts with nothing typed
            if field(st, "conv_group", "length") != value {
                set(st, "conv_input", "");
            }
            set(st, "conv_group", value);
        }
        "from" => set(st, &format!("conv_from_{}", g.id), value),
        _ => set(st, &format!("conv_to_{}", g.id), value),
    }
    let now = this(st);
    let recent = &mut st.saved.data.recent;
    recent.retain(|r| *r != now);
    recent.insert(0, now);
    recent.truncate(calc::data::MAX_RECENT);
}

/// A chip: Save this conversion (or unsave it), or use a saved or recent one.
pub fn chip(st: &mut State, key: &str, value: &str) -> Option<String> {
    match key {
        "save" => {
            let saved = &mut st.saved.data.saved;
            if let Some(i) = saved.iter().position(|s| s == value) {
                saved.remove(i);
                Some(w("calc_conversion_unsaved"))
            } else {
                saved.insert(0, value.to_string());
                saved.truncate(calc::data::MAX_SAVED);
                Some(w("calc_conversion_saved"))
            }
        }
        "use" => {
            let p: Vec<&str> = value.split('|').collect();
            if let [g, f, t] = p.as_slice() {
                set(st, "conv_group", g);
                set(st, &format!("conv_from_{g}"), f);
                set(st, &format!("conv_to_{g}"), t);
            }
            None
        }
        _ => {
            let _ = fill;
            None
        }
    }
}
