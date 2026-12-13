//! What Calculator keeps (0.20.4's `CalcStore.kt`): its settings, history, the memory number, saved and recent
//! conversions; the app's own export file (readable both ways with 0.20.4); and the takeover from 0.20.4's files.

use std::collections::BTreeMap;

use serde_json::{json, Map, Value};

use crate::MAX_KEYS;

/// "Start in": where you left it.
pub const START_LAST: &str = "last";
/// Currency: not asked yet.
pub const CURRENCY_ASK: i64 = 0;
/// Currency: on.
pub const CURRENCY_ON: i64 = 1;
/// Currency: off.
pub const CURRENCY_OFF: i64 = 2;
/// History kept (plus pinned sums).
pub const MAX_HISTORY: usize = 200;
/// Saved conversions kept.
pub const MAX_SAVED: usize = 20;
/// Recent conversions kept.
pub const MAX_RECENT: usize = 8;
/// The longest sum kept (as it reads on screen).
pub const MAX_SUM: usize = 2000;
/// The biggest file Import takes.
pub const MAX_IMPORT: usize = 5 * 1024 * 1024;
/// Bin kinds (kept as 0.20.4's, so its bin entries can be put back).
pub const BIN_SUM: &str = "calc_sum";
/// A cleared history.
pub const BIN_HISTORY: &str = "calc_history";
/// Cleared saved conversions.
pub const BIN_SAVED: &str = "calc_saved";

/// What's in the settings file that's about this phone, not a setting: never exported, never taken from a file.
pub const PHONE_ONLY: [&str; 5] = ["mode", "keys", "ans", "scientific", "f_*"];

/// Calculator's own settings, with 0.20.4's keys and defaults.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Angles in degrees.
    pub degrees: bool,
    /// Decimal places to show: −1 is as many as it needs (−1 to 10).
    pub places: i64,
    /// Thousands grouped.
    pub grouping: bool,
    /// Keys vibrate.
    pub vibrate: bool,
    /// History kept.
    pub keep_history: bool,
    /// "last" or a mode id.
    pub start_in: String,
    /// Answers as fractions.
    pub fractions: bool,
    /// Fractions over 1 as 1 1/2.
    pub mixed: bool,
    /// GST rate in percent (0 to 100), kept as text as 0.20.4 does.
    pub gst_rate: f64,
    /// Fuel prices in cents a litre.
    pub fuel_cents: bool,
    /// Currency: ask, on or off.
    pub currency: i64,
    /// Round cash to 5c (new): adds a cash total to GST and Tip and split.
    pub cash_round: bool,
    /// Electricity price in cents a kWh (new), or None (not set).
    pub power_price: Option<f64>,
    /// Paint covers, m² a litre (new): 16 to start with.
    pub paint_cover: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            degrees: true,
            places: -1,
            grouping: true,
            vibrate: true,
            keep_history: true,
            start_in: START_LAST.into(),
            fractions: false,
            mixed: true,
            gst_rate: 10.0,
            fuel_cents: true,
            currency: CURRENCY_ASK,
            cash_round: false,
            power_price: None,
            paint_cover: 16.0,
        }
    }
}

impl Settings {
    /// From the settings file's values (0.20.4's `plenty_calculator`), each checked as 0.20.4 reads it.
    pub fn from_values(v: &Map<String, Value>) -> Settings {
        let d = Settings::default();
        let b = |k: &str, def: bool| v.get(k).and_then(Value::as_bool).unwrap_or(def);
        let i = |k: &str, def: i64| v.get(k).and_then(Value::as_i64).unwrap_or(def);
        let num = |x: &Value| {
            x.as_str()
                .and_then(|s| s.parse::<f64>().ok())
                .or_else(|| x.as_f64())
        };
        let gst = v
            .get("gst_rate")
            .and_then(|g| {
                g.as_str()
                    .and_then(|s| s.parse::<f64>().ok())
                    .or_else(|| g.as_f64())
            })
            .filter(|g| (0.0..=100.0).contains(g))
            .unwrap_or(d.gst_rate);
        let start = v
            .get("start_in")
            .and_then(Value::as_str)
            .unwrap_or(START_LAST)
            .to_string();
        Settings {
            degrees: b("degrees", d.degrees),
            places: i("places", d.places).clamp(-1, 10),
            grouping: b("grouping", d.grouping),
            vibrate: b("vibrate", d.vibrate),
            keep_history: b("keep_history", d.keep_history),
            start_in: if start == START_LAST || crate::modes::is_mode(&start) {
                start
            } else {
                START_LAST.into()
            },
            fractions: b("fractions", d.fractions),
            mixed: b("mixed", d.mixed),
            gst_rate: gst,
            fuel_cents: b("fuel_cents", d.fuel_cents),
            currency: match i("currency", d.currency) {
                c @ (CURRENCY_ASK | CURRENCY_ON | CURRENCY_OFF) => c,
                _ => CURRENCY_ASK,
            },
            cash_round: b("cash_round", d.cash_round),
            power_price: v
                .get("power_price")
                .and_then(num)
                .filter(|p| *p > 0.0 && *p < 10_000.0),
            paint_cover: v
                .get("paint_cover")
                .and_then(num)
                .filter(|c| *c > 0.0 && *c <= 100.0)
                .unwrap_or(d.paint_cover),
        }
    }

    /// As the settings file's values (`gst_rate` as text, as 0.20.4 writes it).
    pub fn to_values(&self) -> Map<String, Value> {
        let mut m = Map::new();
        m.insert("degrees".into(), json!(self.degrees));
        m.insert("places".into(), json!(self.places));
        m.insert("grouping".into(), json!(self.grouping));
        m.insert("vibrate".into(), json!(self.vibrate));
        m.insert("keep_history".into(), json!(self.keep_history));
        m.insert("start_in".into(), json!(self.start_in));
        m.insert("fractions".into(), json!(self.fractions));
        m.insert("mixed".into(), json!(self.mixed));
        m.insert("gst_rate".into(), json!(format!("{:?}", self.gst_rate)));
        m.insert("fuel_cents".into(), json!(self.fuel_cents));
        m.insert("currency".into(), json!(self.currency));
        m.insert("cash_round".into(), json!(self.cash_round));
        if let Some(p) = self.power_price {
            m.insert("power_price".into(), json!(format!("{p:?}")));
        }
        m.insert(
            "paint_cover".into(),
            json!(format!("{:?}", self.paint_cover)),
        );
        m
    }

    /// Decimal places, or None for as many as it needs.
    pub fn places_or_none(&self) -> Option<u32> {
        u32::try_from(self.places).ok()
    }
}

/// One past sum.
#[derive(Debug, Clone, PartialEq)]
pub struct Entry {
    /// The sum as it read ("12 × 3").
    pub sum: String,
    /// Its keys.
    pub keys: Vec<String>,
    /// The answer.
    pub answer: f64,
    /// When (milliseconds since 1970).
    pub at: i64,
    /// Pinned: sits at the top and stays when history is cleared.
    pub pinned: bool,
}

impl Entry {
    /// From saved or imported JSON, or None if it isn't a usable one: a sum to show, a real answer, and no more
    /// keys than a sum can have.
    pub fn from_json(o: &Value) -> Option<Entry> {
        let o = o.as_object()?;
        let sum = o
            .get("sum")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let answer = o.get("answer").and_then(Value::as_f64).unwrap_or(f64::NAN);
        let keys: Vec<String> = match o.get("keys") {
            Some(Value::Array(a)) => a
                .iter()
                .map(|k| k.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()?,
            _ => vec![],
        };
        let at = o.get("at").and_then(Value::as_i64).unwrap_or(0).max(0);
        let pinned = o.get("pinned").and_then(Value::as_bool).unwrap_or(false);
        if sum.trim().is_empty()
            || sum.chars().count() > MAX_SUM
            || !answer.is_finite()
            || keys.len() > MAX_KEYS
            || keys.iter().any(|k| k.chars().count() > 8)
        {
            return None;
        }
        Some(Entry {
            sum,
            keys,
            answer,
            at,
            pinned,
        })
    }

    /// As JSON (`pinned` only when it is).
    pub fn to_json(&self) -> Value {
        let mut o =
            json!({ "sum": self.sum, "keys": self.keys, "answer": self.answer, "at": self.at });
        if self.pinned {
            if let Some(m) = o.as_object_mut() {
                m.insert("pinned".into(), json!(true));
            }
        }
        o
    }

    fn same(&self, o: &Entry) -> bool {
        self.sum == o.sum && self.at == o.at
    }
}

/// History: newest first.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct History {
    /// The sums.
    pub list: Vec<Entry>,
}

impl History {
    /// From the saved list (one bad entry is skipped, not the whole history).
    pub fn from_json(v: &Value) -> History {
        History {
            list: v
                .as_array()
                .map(|a| a.iter().filter_map(Entry::from_json).collect())
                .unwrap_or_default(),
        }
    }

    /// As the saved list.
    pub fn to_json(&self) -> Value {
        Value::Array(self.list.iter().map(Entry::to_json).collect())
    }

    /// Adds a sum: the same sum and answer again moves to the top, keeping its pin.
    pub fn add(&mut self, e: Entry) {
        let pinned = self
            .list
            .iter()
            .any(|o| o.sum == e.sum && o.answer == e.answer && o.pinned);
        self.list
            .retain(|o| !(o.sum == e.sum && o.answer == e.answer));
        self.list.insert(0, Entry { pinned, ..e });
        self.keep();
    }

    /// Pins or unpins a sum.
    pub fn pin(&mut self, e: &Entry, on: bool) {
        for o in &mut self.list {
            if o.same(e) {
                o.pinned = on;
            }
        }
    }

    /// Takes a sum out, giving what went (for the bin).
    pub fn delete(&mut self, e: &Entry) -> Vec<Entry> {
        let gone: Vec<Entry> = self.list.iter().filter(|o| o.same(e)).cloned().collect();
        self.list.retain(|o| !o.same(e));
        gone
    }

    /// Clears history (pinned sums stay unless `pins`), giving what went (for the bin, as one item).
    pub fn clear(&mut self, pins: bool) -> Vec<Entry> {
        let gone: Vec<Entry> = self
            .list
            .iter()
            .filter(|o| pins || !o.pinned)
            .cloned()
            .collect();
        self.list.retain(|o| !pins && o.pinned);
        gone
    }

    /// Puts sums back from the bin (those not already there). True if any came back.
    pub fn put_back(&mut self, data: &str) -> bool {
        let Ok(Value::Array(a)) = serde_json::from_str::<Value>(data) else {
            return false;
        };
        let back: Vec<Entry> = a
            .iter()
            .take(MAX_HISTORY * 2)
            .filter_map(Entry::from_json)
            .collect();
        if back.is_empty() {
            return false;
        }
        for n in back {
            if !self.list.iter().any(|o| o.same(&n)) {
                self.list.push(n);
            }
        }
        self.keep();
        true
    }

    /// Pinned first, then newest first.
    pub fn shown(&self) -> Vec<&Entry> {
        self.list
            .iter()
            .filter(|e| e.pinned)
            .chain(self.list.iter().filter(|e| !e.pinned))
            .collect()
    }

    /// Keeps every pinned sum (up to 200) and the newest 200 others, newest first.
    fn keep(&mut self) {
        let mut kept: Vec<Entry> = self
            .list
            .iter()
            .filter(|e| e.pinned)
            .take(MAX_HISTORY)
            .cloned()
            .collect();
        kept.extend(
            self.list
                .iter()
                .filter(|e| !e.pinned)
                .take(MAX_HISTORY)
                .cloned(),
        );
        kept.sort_by_key(|e| std::cmp::Reverse(e.at));
        self.list = kept;
    }
}

/// A conversion as stored ("length|cm|in"): short, and only letters, digits and _ between the bars.
pub fn is_conversion(s: &str) -> bool {
    let parts: Vec<&str> = s.split('|').collect();
    let ok = |p: &str, lower: bool| {
        (1..=12).contains(&p.len())
            && p.bytes().all(|b| {
                if lower {
                    b.is_ascii_lowercase()
                } else {
                    b.is_ascii_alphanumeric() || b == b'_'
                }
            })
    };
    matches!(parts.as_slice(), [g, f, t] if ok(g, true) && ok(f, false) && ok(t, false))
}

fn conversions(v: Option<&Value>) -> Vec<String> {
    v.and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .take(100)
                .filter_map(|x| x.as_str())
                .filter(|s| is_conversion(s))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Your data: history, the memory number (None when empty), saved and recent conversions.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Data {
    /// History.
    pub history: History,
    /// The memory keys' number.
    pub memory: Option<f64>,
    /// Saved conversions.
    pub saved: Vec<String>,
    /// Recent conversions.
    pub recent: Vec<String>,
}

/// What Import did, for its message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Imported {
    /// "Added 12 sums to your history"
    Added(usize),
    /// "Nothing new: those sums are already in your history"
    Nothing,
    /// Saved conversions or the memory number came in, but no new sums.
    Extras,
    /// "That file is too big to be a Plenty Calculator history."
    TooBig,
    /// It isn't a Calculator history.
    NotHistory,
}

impl Data {
    /// The app's export file: `{"app":"calculator","history":[…],"memory":n,"saved":[…],"recent":[…]}`, two-space
    /// indented as 0.20.4 writes it.
    pub fn export(&self) -> String {
        let mut o = Map::new();
        o.insert("app".into(), json!("calculator"));
        o.insert("history".into(), self.history.to_json());
        if let Some(m) = self.memory {
            o.insert("memory".into(), json!(m));
        }
        o.insert("saved".into(), json!(self.saved));
        o.insert("recent".into(), json!(self.recent));
        serde_json::to_string_pretty(&Value::Object(o)).unwrap_or_default()
    }

    /// The export file's name: `plenty-calculator-YYYY-MM-DD-HHmm.json`.
    pub fn file_name(stamp: &str) -> String {
        format!("plenty-calculator-{stamp}.json")
    }

    /// Brings in an export file: adds the sums and conversions you don't have; its memory number only if yours is
    /// empty.
    pub fn import(&mut self, bytes: &[u8]) -> Imported {
        if bytes.len() > MAX_IMPORT {
            return Imported::TooBig;
        }
        let Ok(Value::Object(o)) = serde_json::from_slice::<Value>(bytes) else {
            return Imported::NotHistory;
        };
        let Some(Value::Array(a)) = o.get("history") else {
            return Imported::NotHistory;
        };
        let new_saved: Vec<String> = conversions(o.get("saved"))
            .into_iter()
            .filter(|s| !self.saved.contains(s))
            .collect();
        self.saved.extend(new_saved.iter().cloned());
        self.saved.truncate(MAX_SAVED);
        let mut recent = self.recent.clone();
        recent.extend(conversions(o.get("recent")));
        let mut seen = std::collections::HashSet::new();
        recent.retain(|r| seen.insert(r.clone()));
        recent.truncate(MAX_RECENT);
        self.recent = recent;
        let memory = o
            .get("memory")
            .and_then(Value::as_f64)
            .filter(|m| m.is_finite());
        let took_memory = self.memory.is_none() && memory.is_some();
        if took_memory {
            self.memory = memory;
        }
        let mut add: Vec<Entry> = Vec::new();
        for e in a.iter().take(MAX_HISTORY * 5).filter_map(Entry::from_json) {
            if !add.iter().any(|x| x.same(&e)) && !self.history.list.iter().any(|x| x.same(&e)) {
                add.push(e);
            }
        }
        if add.is_empty() {
            return if new_saved.is_empty() && !took_memory {
                Imported::Nothing
            } else {
                Imported::Extras
            };
        }
        self.history.list.extend(add.iter().cloned());
        self.history.keep();
        // what was actually added (an old sum past the newest 200 isn't kept)
        Imported::Added(
            add.iter()
                .filter(|e| self.history.list.iter().any(|x| x.same(e)))
                .count(),
        )
    }
}

/// 0.20.4's files, as `plenty_store::takeover` reads them (each `shared_prefs` file's values, typed JSON as
/// `Pref::plain` gives), turned into Calculator's settings and data. `prefs` is `plenty_calculator`, `data`
/// `plenty_calculator_data`, `history` `plenty_calculator_history`.
pub fn take_over(
    prefs: &Map<String, Value>,
    data: &Map<String, Value>,
    history: &Map<String, Value>,
) -> (Settings, Data, PhoneOwn) {
    let settings = Settings::from_values(prefs);
    // before 0.20.0 the memory number and conversions were in the settings file
    let pick = |k: &str| data.get(k).or_else(|| prefs.get(k));
    // the memory: a double stored as its raw 64-bit pattern; not a number means empty
    let memory = pick("memory")
        .and_then(Value::as_i64)
        .map(|bits| f64::from_bits(bits as u64))
        .filter(|m| m.is_finite());
    let list = |k: &str| {
        pick(k)
            .and_then(Value::as_str)
            .and_then(|s| serde_json::from_str::<Value>(s).ok())
            .map(|v| conversions(Some(&v)))
            .unwrap_or_default()
    };
    let hist = history
        .get("list")
        .and_then(Value::as_str)
        .and_then(|s| serde_json::from_str::<Value>(s).ok())
        .map(|v| History::from_json(&v))
        .unwrap_or_default();
    let mut saved = list("saved");
    saved.truncate(MAX_SAVED);
    let mut recent = list("recent");
    recent.truncate(MAX_RECENT);
    let own = PhoneOwn::from_values(prefs);
    (
        settings,
        Data {
            history: hist,
            memory,
            saved,
            recent,
        },
        own,
    )
}

/// What's this phone's own (never exported): the mode on screen, the sum on screen and its answer, the boxes typed in.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PhoneOwn {
    /// The mode on screen.
    pub mode: String,
    /// The sum on screen.
    pub keys: Vec<String>,
    /// Its last answer.
    pub ans: f64,
    /// What's typed in tools and the converter (`f_<name>`), by name.
    pub fields: BTreeMap<String, String>,
}

impl PhoneOwn {
    /// From 0.20.4's settings file (`mode`, the old `scientific` switch, `keys`, `ans` as raw bits, `f_*`).
    pub fn from_values(v: &Map<String, Value>) -> PhoneOwn {
        let mode = v
            .get("mode")
            .and_then(Value::as_str)
            .filter(|m| crate::modes::is_mode(m))
            .map(str::to_string)
            .unwrap_or_else(|| {
                if v.get("scientific")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    "scientific"
                } else {
                    "basic"
                }
                .into()
            });
        let keys: Vec<String> = v
            .get("keys")
            .and_then(Value::as_str)
            .and_then(|s| serde_json::from_str::<Vec<String>>(s).ok())
            .filter(|k| k.len() <= MAX_KEYS)
            .unwrap_or_default();
        let ans = v
            .get("ans")
            .and_then(Value::as_i64)
            .map(|b| f64::from_bits(b as u64))
            .filter(|a| a.is_finite())
            .unwrap_or(0.0);
        let fields = v
            .iter()
            .filter_map(|(k, val)| {
                k.strip_prefix("f_").and_then(|n| {
                    val.as_str()
                        .map(|s| (n.to_string(), s.chars().take(200).collect()))
                })
            })
            .collect();
        PhoneOwn {
            mode,
            keys,
            ans,
            fields,
        }
    }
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

    fn e(sum: &str, answer: f64, at: i64) -> Entry {
        Entry {
            sum: sum.into(),
            keys: vec![],
            answer,
            at,
            pinned: false,
        }
    }

    #[test]
    fn settings_defaults_and_limits() {
        let s = Settings::default();
        assert!(
            s.degrees && s.grouping && s.keep_history && s.mixed && s.fuel_cents && !s.fractions
        );
        assert_eq!(
            (s.places, s.gst_rate, s.currency, s.start_in.as_str()),
            (-1, 10.0, CURRENCY_ASK, START_LAST)
        );
        let odd: Map<String, Value> = serde_json::from_str(
            r#"{"places": 99, "gst_rate": "150", "start_in": "nowhere", "currency": 7}"#,
        )
        .unwrap();
        let s = Settings::from_values(&odd);
        assert_eq!(
            (s.places, s.gst_rate, s.start_in.as_str(), s.currency),
            (10, 10.0, START_LAST, CURRENCY_ASK)
        );
        let round = Settings::from_values(
            &Settings {
                gst_rate: 15.0,
                places: 2,
                ..Settings::default()
            }
            .to_values(),
        );
        assert_eq!((round.gst_rate, round.places), (15.0, 2));
        assert_eq!(Settings::default().to_values()["gst_rate"], "10.0");
    }

    #[test]
    fn history_rules() {
        let mut h = History::default();
        h.add(e("1 + 1", 2.0, 1));
        h.add(e("2 × 3", 6.0, 2));
        h.pin(&h.list[1].clone(), true);
        // the same sum again moves to the top and keeps its pin
        h.add(e("1 + 1", 2.0, 3));
        assert_eq!(h.list[0].sum, "1 + 1");
        assert!(h.list[0].pinned);
        assert_eq!(h.list.len(), 2);
        assert_eq!(h.shown()[0].sum, "1 + 1");
        // clearing keeps pins; what went is given for the bin
        let gone = h.clear(false);
        assert_eq!((gone.len(), h.list.len()), (1, 1));
        let data = Value::Array(gone.iter().map(Entry::to_json).collect()).to_string();
        assert!(h.put_back(&data));
        assert_eq!(h.list.len(), 2);
        // 200 kept, plus pins
        for i in 0..250 {
            h.add(e(&format!("{i} + 0"), f64::from(i), 100 + i64::from(i)));
        }
        assert_eq!(h.list.len(), MAX_HISTORY + 1);
    }

    #[test]
    fn bad_entries_are_skipped() {
        let v: Value = serde_json::from_str(r#"[{"sum":"1 + 1","keys":["1","+","1"],"answer":2,"at":5},{"sum":"","answer":1},{"sum":"x","answer":"no"},{"sum":"y","answer":1,"keys":["toolongakey"]},7]"#).unwrap();
        let h = History::from_json(&v);
        assert_eq!(h.list.len(), 1);
        assert_eq!(h.list[0].keys, vec!["1", "+", "1"]);
    }

    #[test]
    fn export_and_import_both_ways() {
        let mut d = Data {
            memory: Some(42.5),
            saved: vec!["length|cm|in".into()],
            recent: vec!["weight|kg|lb".into()],
            ..Data::default()
        };
        d.history.add(e("12 × 3", 36.0, 10));
        let file = d.export();
        assert!(file.starts_with("{\n  \"app\": \"calculator\""));
        // 0.20.4's own file shape comes in
        let mut fresh = Data::default();
        assert_eq!(fresh.import(file.as_bytes()), Imported::Added(1));
        assert_eq!(fresh.memory, Some(42.5));
        assert_eq!(fresh.saved, vec!["length|cm|in"]);
        assert_eq!(fresh.import(file.as_bytes()), Imported::Nothing);
        let mut other = Data {
            memory: Some(1.0),
            ..Data::default()
        };
        other.history.add(e("12 × 3", 36.0, 10));
        assert_eq!(other.import(file.as_bytes()), Imported::Extras);
        assert_eq!(other.memory, Some(1.0));
        assert_eq!(fresh.import(b"not json"), Imported::NotHistory);
        assert_eq!(fresh.import(br#"{"app":"notes"}"#), Imported::NotHistory);
        assert_eq!(fresh.import(&vec![b' '; MAX_IMPORT + 1]), Imported::TooBig);
        assert!(
            is_conversion("length|nmi|ft")
                && !is_conversion("Length|cm|in")
                && !is_conversion("a|b")
                && !is_conversion("x|<b>|c")
        );
        assert_eq!(
            Data::file_name("2026-12-14-0930"),
            "plenty-calculator-2026-12-14-0930.json"
        );
    }

    #[test]
    fn takes_over_0_20_4() {
        let prefs: Map<String, Value> = serde_json::from_value(json!({
            "degrees": false, "places": 2, "gst_rate": "15.0", "mode": "gst", "keys": "[\"1\",\"+\",\"2\"]",
            "ans": 4_616_189_618_054_758_400_i64, "f_gst_amount": "110", "currency": 1
        }))
        .unwrap();
        let data: Map<String, Value> = serde_json::from_value(json!({
            "memory": 42.5f64.to_bits() as i64, "saved": "[\"length|cm|in\",\"bad one\"]", "recent": "[\"weight|kg|lb\"]"
        }))
        .unwrap();
        let history: Map<String, Value> = serde_json::from_value(json!({
            "list": "[{\"sum\":\"12 × 3\",\"keys\":[\"1\",\"2\",\"×\",\"3\"],\"answer\":36.0,\"at\":1797125439000,\"pinned\":true}]"
        }))
        .unwrap();
        let (s, d, own) = take_over(&prefs, &data, &history);
        assert_eq!(
            (s.degrees, s.places, s.gst_rate, s.currency),
            (false, 2, 15.0, CURRENCY_ON)
        );
        assert_eq!(d.memory, Some(42.5));
        assert_eq!(d.saved, vec!["length|cm|in"]);
        assert_eq!(d.recent, vec!["weight|kg|lb"]);
        assert!(d.history.list[0].pinned);
        assert_eq!(own.mode, "gst");
        assert_eq!(own.keys, vec!["1", "+", "2"]);
        assert_eq!(own.ans, 4.0);
        assert_eq!(own.fields["gst_amount"], "110");
        // empty memory (not a number) stays empty; before 0.20.0 the data was in the settings file
        let nan = f64::NAN.to_bits() as i64;
        let old: Map<String, Value> = serde_json::from_value(
            json!({"memory": nan, "scientific": true, "saved": "[\"area|ha|acre\"]"}),
        )
        .unwrap();
        let (_, d, own) = take_over(&old, &Map::new(), &Map::new());
        assert_eq!(d.memory, None);
        assert_eq!(d.saved, vec!["area|ha|acre"]);
        assert_eq!(own.mode, "scientific");
    }
}
