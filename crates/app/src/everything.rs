//! Export everything and Transfer between devices by file (0.20.4's `PlentyEverything`, the same file both ways):
//! `data/plenty-calculator-….json` (the app's own file) and `settings.json` (the shared settings and
//! Calculator's), in a `.plenty` zip.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry, Info, Part};
use serde_json::{json, Map, Value};

use crate::State;

/// The file's name, as 0.20.4 names it (its data kind is "history").
pub fn file_name(day: &str) -> String {
    format!("plenty-history-everything-{day}.plenty")
}

/// The settings part, as 0.20.4's settings file writes it.
fn settings_json(saved: &crate::store::Saved) -> Vec<u8> {
    let mut o = Map::new();
    o.insert("plenty_settings".into(), json!(1));
    o.insert("app".into(), json!("org.plentysoftware.calculator"));
    o.insert("Prefs".into(), Value::Object(saved.shared.to_prefs()));
    o.insert(
        "plenty_calculator".into(),
        Value::Object(saved.settings.to_values()),
    );
    Value::Object(o).to_string().into_bytes()
}

/// Everything, as the file.
pub fn export(saved: &crate::store::Saved, stamp: &str, now: i64) -> Option<Vec<u8>> {
    export_parts(saved, stamp, now, true, true)
}

/// Only the parts ticked (Choose what to export).
pub fn export_parts(
    saved: &crate::store::Saved,
    stamp: &str,
    now: i64,
    with_data: bool,
    with_settings: bool,
) -> Option<Vec<u8>> {
    let data = saved.data.export().into_bytes();
    let data_name = format!("data/{}", calc::data::Data::file_name(stamp));
    let settings = settings_json(saved);
    let mut parts = Vec::new();
    if with_data {
        parts.push(Part::new(
            everything::DATA,
            &[everything::DATA],
            move || Ok(Entry::bytes(&data_name, data)),
        ));
    }
    if with_settings {
        parts.push(Part::new(
            everything::SETTINGS,
            &[everything::SETTINGS],
            move || Ok(Entry::bytes("settings.json", settings)),
        ));
    }
    if parts.is_empty() {
        return None;
    }
    let info = Info {
        app: "org.plentysoftware.calculator".into(),
        app_name: "Plenty Calculator".into(),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        made: now,
    };
    let mut out = Cursor::new(Vec::new());
    everything::write(&mut out, parts, &info).ok()?;
    Some(out.into_inner())
}

/// What bringing a file in did, in words.
pub fn import(st: &mut State, bytes: &[u8]) -> String {
    import_parts(st, bytes, true, true)
}

/// What an Export everything file holds: its data, and its settings (None: not such a file).
pub fn holds(bytes: &[u8]) -> Option<(bool, bool)> {
    let mut data = Vec::new();
    let o = everything::open(Cursor::new(bytes), &mut data).ok()??;
    Some((
        o.data_name.is_some() && !data.is_empty(),
        o.files.contains_key("settings.json"),
    ))
}

/// Only the parts ticked (Choose what to import).
pub fn import_parts(st: &mut State, bytes: &[u8], with_data: bool, with_settings: bool) -> String {
    let mut data = Vec::new();
    let opened = match everything::open(Cursor::new(bytes), &mut data) {
        Ok(Some(o)) => o,
        // not an Export everything file: perhaps the app's own history file
        _ => {
            return match st.saved.data.import(bytes) {
                calc::data::Imported::Added(n) => crate::words::count("calc_imported", n),
                calc::data::Imported::Nothing => crate::words::w("calc_import_nothing"),
                calc::data::Imported::Extras => crate::words::w("calc_import_extras"),
                calc::data::Imported::TooBig => crate::words::w("calc_import_too_big"),
                calc::data::Imported::NotHistory => crate::words::w("calc_not_history"),
            };
        }
    };
    let mut said = Vec::new();
    if with_data && opened.data_name.is_some() && !data.is_empty() {
        said.push(match st.saved.data.import(&data) {
            calc::data::Imported::Added(n) => crate::words::count("calc_imported", n),
            calc::data::Imported::Extras => crate::words::w("calc_import_extras"),
            _ => crate::words::w("calc_import_nothing"),
        });
    }
    if !with_settings {
        return if said.is_empty() {
            plenty_ui::words::word("plenty_everything_nothing").to_string()
        } else {
            said.join("\n")
        };
    }
    if let Some(s) = opened
        .files
        .get("settings.json")
        .and_then(|b| serde_json::from_slice::<Value>(b).ok())
    {
        let prefs = s
            .get("Prefs")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        let calc = s
            .get("plenty_calculator")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        if !prefs.is_empty() {
            st.saved.shared = plenty_ui::shared::Shared::from_prefs(&prefs);
        }
        if !calc.is_empty() {
            let mut new = calc::data::Settings::from_values(&calc);
            // currency is protected: a file can turn it off, never on (handover §9)
            if new.currency == calc::data::CURRENCY_ON
                && st.saved.settings.currency != calc::data::CURRENCY_ON
            {
                new.currency = st.saved.settings.currency;
            }
            st.saved.settings = new;
        }
        let n = (prefs.len() + calc.len()).to_string();
        said.push(plenty_ui::words::word("plenty_everything_did_settings").replace("%1$d", &n));
    }
    if said.is_empty() {
        plenty_ui::words::word("plenty_everything_nothing").to_string()
    } else {
        said.join("\n")
    }
}

/// What's stored, for its dialog.
pub fn whats_stored(st: &State) -> String {
    let d = &st.saved.data;
    let pinned = d.history.list.iter().filter(|e| e.pinned).count();
    let mut sums = crate::words::count("calc_data_sums", d.history.list.len());
    if pinned > 0 {
        sums.push_str(&format!(" ({pinned} pinned)"));
    }
    let memory = d
        .memory
        .map(|m| crate::words::fill("calc_memory_now", &[&st.show(&calc::Num::from_f64(m))]))
        .unwrap_or_else(|| crate::words::w("calc_memory_empty"));
    let recent = match d.recent.len() {
        1 => "1 recent conversion".to_string(),
        n => format!("{n} recent conversions"),
    };
    format!(
        "{sums}\n{memory}\n{}\n{recent}",
        crate::words::count("calc_bin_saved", d.saved.len())
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::*;

    fn state(saved: crate::store::Saved) -> State {
        State {
            saved,
            pad: calc::pad::Pad::default(),
            second: false,
            nav: plenty_ui::shared::Nav::default(),
            hist_query: String::new(),
            hist_index: vec![],
            held: None,
            files: None,
            offset: 0,
            picker_query: String::new(),
            confirming: None,
            editing: None,
            ss_back: 0,
            conv_choosing: None,
            backup_password: false,
            locked_file: None,
            country: "AU".into(),
            pass_for: None,
            picking: None,
            chosen: vec![],
        }
    }

    #[test]
    fn export_everything_comes_back() {
        let mut saved = crate::store::Saved::default();
        saved.settings.places = 3;
        saved.shared.choices.bold = true;
        saved.data.memory = Some(7.5);
        saved.data.saved = vec!["length|cm|in".into()];
        let e = calc::data::Entry {
            sum: "2 × 3".into(),
            keys: vec!["2".into(), "×".into(), "3".into()],
            answer: 6.0,
            at: 1_765_000_000_000,
            pinned: false,
        };
        saved.data.history.add(e.clone());
        saved.data.history.pin(&e, true);
        let file = export(&saved, "2026-12-13_15-40", 1_765_000_000_000).unwrap();
        // a zip, with 0.20.4's names
        assert_eq!(&file[..2], b"PK");
        let mut back = state(crate::store::Saved::default());
        let said = import(&mut back, &file);
        assert!(!said.is_empty());
        assert_eq!(back.saved.settings.places, 3);
        assert!(back.saved.shared.choices.bold);
        assert_eq!(back.saved.data.history.list.len(), 1);
        assert!(back.saved.data.history.list[0].pinned);
    }

    #[test]
    fn a_file_never_turns_currency_on() {
        let mut saved = crate::store::Saved::default();
        saved.settings.currency = calc::data::CURRENCY_ON;
        let file = export(&saved, "2026-12-13_15-40", 0).unwrap();
        let mut back = state(crate::store::Saved::default());
        let was = back.saved.settings.currency;
        import(&mut back, &file);
        assert_eq!(back.saved.settings.currency, was);
    }

    #[test]
    fn rubbish_is_a_message_not_a_crash() {
        let mut back = state(crate::store::Saved::default());
        assert!(!import(&mut back, b"not a file at all").is_empty());
    }
}
