//! Export everything and Transfer between devices by file (0.20.4's `PlentyEverything`, the same file both ways):
//! `data/plenty-calculator-….json` (the app's own file) and `settings.json` (the shared settings and
//! Calculator's), in a `.plenty` zip. The app's own file carries the recycle bin too, as `bin` (0.20.4's bin
//! entries), which 0.20.4 and older builds pass over: bringing a backup back puts it back in the bin.

use std::io::Cursor;

use plenty_backup::everything::{self, Entry, Info, Part};
use plenty_store::takeover::{self, BinEntry};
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
    let data = with_bin(saved.data.export(), &saved.bin).into_bytes();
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

/// The app's own file with the bin added as `bin`.
fn with_bin(text: String, bin: &[BinEntry]) -> String {
    if bin.is_empty() {
        return text;
    }
    match serde_json::from_str::<Value>(&text) {
        Ok(Value::Object(mut o)) => {
            o.insert(
                "bin".into(),
                Value::Array(bin.iter().map(crate::store::bin_json).collect()),
            );
            serde_json::to_string_pretty(&Value::Object(o)).unwrap_or(text)
        }
        _ => text,
    }
}

/// The sums a bin entry holds (a deleted sum, a cleared history).
fn sums_of(e: &BinEntry) -> Vec<calc::data::Entry> {
    if e.kind != calc::data::BIN_SUM && e.kind != calc::data::BIN_HISTORY {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(&e.data) {
        Ok(Value::Array(a)) => a.iter().filter_map(calc::data::Entry::from_json).collect(),
        _ => Vec::new(),
    }
}

/// The saved conversions a bin entry holds.
fn conversions_of(e: &BinEntry) -> Vec<String> {
    if e.kind != calc::data::BIN_SAVED {
        return Vec::new();
    }
    serde_json::from_str::<Vec<String>>(&e.data).unwrap_or_default()
}

fn same_sum(a: &calc::data::Entry, b: &calc::data::Entry) -> bool {
    a.sum == b.sum && a.at == b.at
}

/// Splits the app's own file: the file without what's waiting in this phone's bin (`here`), so bringing it in
/// never brings those back, and the file's own bin.
fn split_bin(data: &[u8], here: &[BinEntry]) -> (Vec<u8>, Vec<BinEntry>) {
    let Ok(Value::Object(mut o)) = serde_json::from_slice::<Value>(data) else {
        return (data.to_vec(), Vec::new());
    };
    let theirs = o
        .remove("bin")
        .map(|b| takeover::read_bin(&b.to_string()).unwrap_or_default())
        .unwrap_or_default();
    let sums: Vec<calc::data::Entry> = here.iter().flat_map(sums_of).collect();
    let saved: Vec<String> = here.iter().flat_map(conversions_of).collect();
    if let Some(Value::Array(a)) = o.get_mut("history") {
        a.retain(|v| {
            calc::data::Entry::from_json(v).is_none_or(|e| !sums.iter().any(|s| same_sum(s, &e)))
        });
    }
    if let Some(Value::Array(a)) = o.get_mut("saved") {
        a.retain(|v| v.as_str().is_none_or(|c| !saved.iter().any(|s| s == c)));
    }
    let out = serde_json::to_vec(&Value::Object(o)).unwrap_or_else(|_| data.to_vec());
    (out, theirs)
}

/// Puts a file's bin entries back in the bin with the time each was deleted, leaving out ones already here (the
/// same entry in the bin, or everything it holds already among the sums or saved conversions) and ones that have
/// waited 30 days.
fn bin_back(st: &mut State, theirs: Vec<BinEntry>, now: i64) {
    for e in theirs {
        let sums = sums_of(&e);
        let saved = conversions_of(&e);
        let d = &st.saved.data;
        let here = if !sums.is_empty() {
            sums.iter()
                .all(|s| d.history.list.iter().any(|x| same_sum(x, s)))
        } else if !saved.is_empty() {
            saved.iter().all(|c| d.saved.contains(c))
        } else {
            // not one of ours
            true
        };
        if here
            || now - e.at >= crate::store::BIN_DAYS * 86_400_000
            || st.saved.bin.iter().any(|x| x.id == e.id)
        {
            continue;
        }
        st.saved.bin.push(e);
    }
    st.saved.bin.sort_by_key(|e| e.at);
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
        let (data, theirs) = split_bin(&data, &st.saved.bin);
        said.push(match st.saved.data.import(&data) {
            calc::data::Imported::Added(n) => crate::words::count("calc_imported", n),
            calc::data::Imported::Extras => crate::words::w("calc_import_extras"),
            _ => crate::words::w("calc_import_nothing"),
        });
        bin_back(st, theirs, crate::now_ms());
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
            genuine: None,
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
    fn the_bin_goes_in_the_backup_and_comes_back_to_the_bin() {
        let now = crate::now_ms();
        let sum = |s: &str, at: i64| calc::data::Entry {
            sum: s.into(),
            keys: vec!["2".into()],
            answer: 2.0,
            at,
            pinned: false,
        };
        let binned = |id: &str, e: &calc::data::Entry, at: i64| BinEntry {
            id: id.into(),
            kind: calc::data::BIN_SUM.into(),
            title: format!("{} = 2", e.sum),
            detail: String::new(),
            at,
            data: Value::Array(vec![e.to_json()]).to_string(),
        };
        let kept = sum("1 + 1", now - 9_000);
        let gone = sum("4 ÷ 2", now - 8_000);
        let old = sum("3 − 1", now - 7_000);
        let mut saved = crate::store::Saved::default();
        saved.data.history.add(kept.clone());
        saved.bin.push(binned("sum-1", &gone, now - 1000));
        // one that has waited 30 days doesn't come back
        saved.bin.push(binned(
            "sum-0",
            &old,
            now - crate::store::BIN_DAYS * 86_400_000,
        ));
        let file = export(&saved, "2026-12-17_09-30", now).unwrap();
        let mut back = state(crate::store::Saved::default());
        import(&mut back, &file);
        assert_eq!(
            back.saved.data.history.list.len(),
            1,
            "the live one is live"
        );
        assert_eq!(back.saved.data.history.list[0].sum, "1 + 1");
        assert_eq!(back.saved.bin.len(), 1, "the binned one is back in the bin");
        assert_eq!(back.saved.bin[0].id, "sum-1");
        assert_eq!(back.saved.bin[0].at, now - 1000, "with the same time");
        // again: nothing new
        import(&mut back, &file);
        assert_eq!(back.saved.bin.len(), 1);
        assert_eq!(back.saved.data.history.list.len(), 1);
        // a backup holding it live doesn't bring it back while it waits in the bin
        let mut live = crate::store::Saved::default();
        live.data.history.add(kept);
        live.data.history.add(gone);
        import(&mut back, &export(&live, "2026-12-17_09-31", now).unwrap());
        assert_eq!(back.saved.data.history.list.len(), 1);
        // and it comes back from the bin
        let data = back.saved.bin[0].data.clone();
        assert!(back.saved.data.history.put_back(&data));
        assert_eq!(back.saved.data.history.list.len(), 2);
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
