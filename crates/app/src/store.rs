//! Keeping Calculator's things on the phone: one small file in the app's own folder, written whole each time (it's
//! a few tens of KB at most). On the first start after the update from 0.20.4, the old app's files are read once
//! (`plenty_store::takeover`) and left where they are.

use std::path::Path;

use calc::data::{take_over, Data, PhoneOwn, Settings};
use plenty_store::takeover::{self, BinEntry};
use plenty_ui::shared::Shared;
use serde_json::{json, Map, Value};

/// The file.
const FILE: &str = "calculator.json";
/// Bin entries are kept this long.
pub const BIN_DAYS: i64 = 30;

/// Everything Calculator keeps.
#[derive(Debug, Clone, Default)]
pub struct Saved {
    /// First open is done.
    pub first_done: bool,
    /// The shared settings.
    pub shared: Shared,
    /// Calculator's own settings.
    pub settings: Settings,
    /// History, memory, conversions.
    pub data: Data,
    /// This phone's own: the mode, the sum on screen, the boxes typed in.
    pub own: PhoneOwn,
    /// The modes used last (Switch to's Recent).
    pub recent_modes: Vec<String>,
    /// The recycle bin.
    pub bin: Vec<BinEntry>,
    /// Currency rates from Frankfurter (one euro in each), their date, and when they were fetched (ms).
    pub rates: Option<(std::collections::BTreeMap<String, f64>, String, i64)>,
    /// App lock, as 0.20.4's `Prefs` kept it (this phone's own: never exported).
    pub lock: plenty_ui::lock::Lock,
}

fn obj(v: Option<&Value>) -> Map<String, Value> {
    v.and_then(Value::as_object).cloned().unwrap_or_default()
}

/// A bin entry as 0.20.4's bin file (and a backup's `bin`) keeps it.
pub(crate) fn bin_json(b: &BinEntry) -> Value {
    json!({"id": b.id, "kind": b.kind, "title": b.title, "detail": b.detail, "at": b.at, "data": b.data})
}

/// Reads what's kept, or takes over from 0.20.4, or starts fresh. `files` is the app's `files` folder.
pub fn load(files: &Path) -> Saved {
    let path = files.join(FILE);
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(Value::Object(o)) = serde_json::from_str::<Value>(&text) {
            return from_json(&o);
        }
    }
    files.parent().map(take_over_from).unwrap_or_default()
}

fn from_json(o: &Map<String, Value>) -> Saved {
    let prefs = obj(o.get("Prefs"));
    let calc = obj(o.get("plenty_calculator"));
    let phone = obj(o.get("phone"));
    let mut data = Data::default();
    if let Some(d) = o.get("data") {
        let _ = data.import(d.to_string().as_bytes());
    }
    let bin = o
        .get("bin")
        .map(|b| takeover::read_bin(&b.to_string()).unwrap_or_default())
        .unwrap_or_default();
    Saved {
        first_done: o
            .get("first_done")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        shared: Shared::from_prefs(&prefs),
        settings: Settings::from_values(&calc),
        data,
        own: PhoneOwn::from_values(&phone),
        recent_modes: phone
            .get("recent_modes")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|m| m.as_str())
                    .filter(|m| calc::modes::is_mode(m))
                    .map(str::to_string)
                    .take(8)
                    .collect()
            })
            .unwrap_or_default(),
        bin,
        rates: o.get("rates").and_then(|r| {
            let rates: std::collections::BTreeMap<String, f64> =
                serde_json::from_value(r.get("rates")?.clone()).ok()?;
            let date = r.get("date")?.as_str()?.to_string();
            let at = r.get("at")?.as_i64()?;
            (rates.len() >= 2).then_some((rates, date, at))
        }),
        lock: plenty_ui::lock::Lock::from_prefs(&obj(o.get("lock"))),
    }
}

/// The old app's files in its folder (`/data/data/org.plentysoftware.calculator`), if any.
fn take_over_from(app_dir: &Path) -> Saved {
    let names = [
        "Prefs",
        "plenty_calculator",
        "plenty_calculator_data",
        "plenty_calculator_history",
    ];
    let left = takeover::read_left(app_dir, &names);
    if left.prefs.is_empty() {
        return Saved::default();
    }
    let plain = |n: &str| -> Map<String, Value> {
        left.prefs
            .get(n)
            .map(|m| m.iter().map(|(k, v)| (k.clone(), v.plain())).collect())
            .unwrap_or_default()
    };
    let shared_prefs = plain("Prefs");
    let (settings, data, own) = take_over(
        &plain("plenty_calculator"),
        &plain("plenty_calculator_data"),
        &plain("plenty_calculator_history"),
    );
    let bin = match &left.bin {
        Some(Ok(b)) => b
            .iter()
            .filter(|e| e.kind.starts_with("calc_"))
            .cloned()
            .collect(),
        _ => vec![],
    };
    Saved {
        // someone who used 0.20.4 has seen its first open
        first_done: true,
        shared: Shared::from_prefs(&shared_prefs),
        settings,
        data,
        own,
        recent_modes: vec![],
        bin,
        // fetched again (0.20.4's rates aren't taken: handover §9)
        rates: None,
        // App lock carries over, so someone who had it on stays locked
        lock: plenty_ui::lock::Lock::from_prefs(&shared_prefs),
    }
}

/// Writes what's kept (a new file, then put in place, so a crash never leaves half a file).
pub fn save(files: &Path, s: &Saved) {
    let data: Value = serde_json::from_str(&s.data.export()).unwrap_or(Value::Null);
    let mut phone = Map::new();
    phone.insert("mode".into(), json!(s.own.mode));
    phone.insert(
        "keys".into(),
        json!(serde_json::to_string(&s.own.keys).unwrap_or_default()),
    );
    phone.insert("ans".into(), json!(s.own.ans.to_bits() as i64));
    for (k, v) in &s.own.fields {
        phone.insert(format!("f_{k}"), json!(v));
    }
    phone.insert("recent_modes".into(), json!(s.recent_modes));
    let o = json!({
        "version": 1,
        "first_done": s.first_done,
        "Prefs": Value::Object(s.shared.to_prefs()),
        "plenty_calculator": Value::Object(s.settings.to_values()),
        "phone": Value::Object(phone),
        "data": data,
        "bin": s.bin.iter().map(bin_json).collect::<Vec<_>>(),
        "rates": s.rates.as_ref().map(|(r, d, at)| json!({"rates": r, "date": d, "at": at})),
        "lock": Value::Object(s.lock.to_prefs()),
    });
    let tmp = files.join(format!("{FILE}.tmp"));
    if std::fs::write(&tmp, o.to_string()).is_ok() {
        let _ = std::fs::rename(&tmp, files.join(FILE));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn keeps_and_reads_back() {
        let dir = std::env::temp_dir().join(format!("plenty-calc-{}", std::process::id()));
        let files = dir.join("files");
        std::fs::create_dir_all(&files).unwrap();
        let mut s = Saved {
            first_done: true,
            ..Saved::default()
        };
        s.settings.places = 2;
        s.data.memory = Some(42.5);
        let e = calc::data::Entry {
            sum: "1 + 1".into(),
            keys: vec!["1".into(), "+".into(), "1".into()],
            answer: 2.0,
            at: 5,
            pinned: false,
        };
        // a new sum comes in unpinned; pinned after
        s.data.history.add(e.clone());
        s.data.history.pin(&e, true);
        s.own.mode = "scientific".into();
        s.own.keys = vec!["7".into()];
        s.recent_modes = vec!["gst".into()];
        s.shared.choices.bold = true;
        save(&files, &s);
        let back = load(&files);
        assert!(back.first_done && back.shared.choices.bold);
        assert_eq!(back.settings.places, 2);
        assert_eq!(back.data.memory, Some(42.5));
        assert!(back.data.history.list[0].pinned);
        assert_eq!(
            (back.own.mode.as_str(), back.own.keys.clone()),
            ("scientific", vec!["7".to_string()])
        );
        assert_eq!(back.recent_modes, vec!["gst"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn takes_over_the_old_apps_files() {
        let dir = std::env::temp_dir().join(format!("plenty-calc-old-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("shared_prefs")).unwrap();
        std::fs::create_dir_all(dir.join("files")).unwrap();
        std::fs::write(
            dir.join("shared_prefs/Prefs.xml"),
            "<map><boolean name=\"plenty_bold\" value=\"true\" /></map>",
        )
        .unwrap();
        std::fs::write(
            dir.join("shared_prefs/plenty_calculator.xml"),
            "<map><int name=\"places\" value=\"4\" /><string name=\"mode\">gst</string></map>",
        )
        .unwrap();
        std::fs::write(dir.join("shared_prefs/plenty_calculator_history.xml"), "<map><string name=\"list\">[{&quot;sum&quot;:&quot;2 × 3&quot;,&quot;answer&quot;:6.0,&quot;at&quot;:9}]</string></map>").unwrap();
        std::fs::write(dir.join("files/plenty_recycle_bin.json"), r#"[{"id":"a","kind":"calc_sum","title":"1 + 1 = 2","at":1,"data":"[]"},{"id":"b","kind":"note","at":2}]"#).unwrap();
        let s = load(&dir.join("files"));
        assert!(s.first_done && s.shared.choices.bold);
        assert_eq!(s.settings.places, 4);
        assert_eq!(s.own.mode, "gst");
        assert_eq!(s.data.history.list[0].sum, "2 × 3");
        assert_eq!(s.bin.len(), 1);
        // the old files are left where they are
        assert!(dir.join("shared_prefs/Prefs.xml").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
