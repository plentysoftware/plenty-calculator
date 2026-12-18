//! On Android: the app's start, the shell's hooks, and the phone's side of [`crate::Phone`].

use std::rc::Rc;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone;

use crate::CalcWindow;

struct Android(&'static ShellPhone);

impl crate::Phone for Android {
    fn opened_at(&self) -> Option<String> {
        // 0.20.4's pinned shortcuts carry the mode in their own extra
        plenty_shell::widget::opened_at(self.0, &[calc::modes::OLD_EXTRA])
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(self.0, url);
    }
    fn genuine(&self) -> Option<bool> {
        plenty_shell::privacy_round::genuine(self.0)
    }
    fn feedback_details(&self) -> String {
        let a = plenty_shell::crash::about(self.0);
        plenty_ui::feedback::details(
            &a.name,
            Some(&a.version),
            None,
            &a.android,
            a.api,
            &a.maker,
            &a.model,
        )
    }
    fn took_new_intent(&self) -> bool {
        plenty_shell::widget::took_new_intent(self.0)
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(self.0, "Plenty Calculator", text);
    }
    fn paste(&self) -> Option<String> {
        plenty_shell::files::paste_text(self.0)
    }
    fn tick(&self) {
        plenty_shell::files::tick(self.0);
    }
    fn pick_date(
        &self,
        now: (i32, u32, u32),
        then: Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>,
    ) {
        let _ = plenty_shell::pickers::date(self.0, now, then);
    }
    fn pick_time(&self, now: (u32, u32), then: Box<dyn FnOnce(Option<(u32, u32)>) + Send>) {
        // the picker shows the clock Format sets is Android's own choice
        let _ = plenty_shell::pickers::time(self.0, now, true, then);
    }
    fn open_system(&self, page: &str) {
        let _ = plenty_shell::files::open_system(self.0, page);
    }
    fn secure_screen(&self, on: bool) {
        let _ = plenty_shell::files::secure_screen(self.0, on);
    }
    fn watch_screenshots(&self) {
        let _ = plenty_shell::files::watch_screenshots(self.0);
    }
    fn screenshot_tried(&self) -> bool {
        plenty_shell::files::screenshot_tried(self.0)
    }
    fn can_notice_screenshots(&self) -> bool {
        plenty_shell::files::can_notice_screenshots(self.0)
    }
    fn android(&self) -> String {
        // API level to Android version, for feedback's details
        match plenty_shell::phone::sdk(self.0) {
            36 => "16".into(),
            35 => "15".into(),
            34 => "14".into(),
            33 => "13".into(),
            32 | 31 => "12".into(),
            30 => "11".into(),
            29 => "10".into(),
            28 => "9".into(),
            27 => "8.1".into(),
            n => format!("API {n}"),
        }
    }
    fn save_file(&self, name: &str, bytes: Vec<u8>, then: Box<dyn FnOnce(bool) + Send>) {
        let phone = self.0;
        let pick = plenty_shell::files::Pick::Create("application/json".into(), name.into());
        let _ = plenty_shell::files::pick(phone, &pick, move |got| {
            then(got.is_some_and(|address| {
                plenty_shell::files::write(phone, &address, &bytes).is_ok()
            }));
        });
    }
    fn open_file(&self, then: Box<dyn FnOnce(Option<Vec<u8>>) + Send>) {
        let phone = self.0;
        let pick = plenty_shell::files::Pick::Open("*/*".into());
        let _ = plenty_shell::files::pick(phone, &pick, move |got| {
            then(got.and_then(|address| plenty_shell::files::read(phone, &address).ok()));
        });
    }
    fn pick_folder(&self, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(self.0, &plenty_shell::files::Pick::Folder, then);
    }
    fn backup(
        &self,
        tree: &str,
        export: &[u8],
        export_name: &str,
        local: &str,
        keep: usize,
    ) -> Result<String, String> {
        backup_into(self.0, tree, export, export_name, local, keep)
    }
    fn has_backup_password(&self) -> bool {
        plenty_shell::secret::has_backup_password(self.0)
    }
    fn set_backup_password(&self, password: Option<&str>) -> Result<(), String> {
        plenty_shell::secret::set_backup_password(self.0, password)
    }
    fn nearby(&self) -> Option<(String, String)> {
        let host = plenty_shell::net::local_address(self.0)?.to_string();
        Some((host, plenty_shell::phone::package(self.0)?))
    }
    fn scan_code(&self, prompt: &str, then: Box<dyn FnOnce(Option<String>) + Send>) {
        let _ = plenty_shell::files::pick(
            self.0,
            &plenty_shell::files::Pick::Code(prompt.into()),
            then,
        );
    }
    fn share_file(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        let path = plenty_shell::files::shared_file(self.0, name)
            .ok_or_else(|| plenty_ui::words::word("plenty_move_failed").to_string())?;
        std::fs::write(&path, bytes)
            .map_err(|_| plenty_ui::words::word("plenty_move_failed").to_string())?;
        plenty_shell::files::share_file(
            self.0,
            &path,
            "application/octet-stream",
            "Plenty Calculator",
        )
    }
    fn country(&self) -> String {
        plenty_shell::phone::country(self.0).unwrap_or_else(|| "AU".into())
    }
    fn ask_fingerprint(&self, then: Box<dyn FnOnce(i32) + Send>) {
        let title = plenty_ui::words::word("plenty_core_lock_fingerprint").to_string();
        let cancel = plenty_ui::words::word("cancel").to_string();
        let asked = plenty_shell::biometric::ask(self.0, &title, &cancel, move |a| {
            then(match a {
                plenty_shell::biometric::Answer::Yes => 1,
                plenty_shell::biometric::Answer::No => 0,
                plenty_shell::biometric::Answer::NotHere => -1,
            });
        });
        let _ = asked;
    }
    fn schedule_backups(&self) {
        let _ = plenty_shell::background::schedule(
            self.0,
            crate::backups::JOB,
            plenty_shell::background::When::Every(24 * 60),
            false,
        );
    }
}

/// One backup into a picked folder (Plenty Core's `schedule::run`, the password from the Keystore).
fn backup_into(
    phone: &ShellPhone,
    tree: &str,
    export: &[u8],
    export_name: &str,
    local: &str,
    keep: usize,
) -> Result<String, String> {
    use plenty_sync::phone::folder::Folder;
    let folder = plenty_shell::files::TreeFolder::new(phone, tree);
    let password = plenty_shell::secret::backup_password(phone);
    plenty_backup::schedule::run(
        export,
        crate::backups::KIND,
        export_name,
        local,
        password.as_deref(),
        keep,
        |n| folder.write(None, n),
        || {
            folder
                .list(None)
                .map(|l| l.into_iter().map(|f| f.name).collect())
        },
        |n| folder.remove(None, n),
    )
    .map_err(|e| e.to_string())
}

/// The scheduled backup (WorkManager wakes the app daily): makes one when it's due, and notes how it went.
fn background_job(job: &str, phone: &ShellPhone) -> bool {
    if job != crate::backups::JOB {
        return true;
    }
    let Some(files) = phone.files() else {
        return false;
    };
    let mut saved = crate::store::load(&files);
    let now = crate::now_ms();
    if !crate::backups::due(&saved, now) {
        return true;
    }
    let offset = plenty_shell::zone::PhoneZone::new(phone).offset(now);
    let local = crate::export_stamp(now + offset);
    let Some(tree) = crate::backups::tree(&saved) else {
        return true;
    };
    let made = match crate::backups::export(&saved, &local, now) {
        Some((bytes, name)) => backup_into(
            phone,
            &tree,
            &bytes,
            &name,
            &local,
            crate::backups::keep(&saved),
        ),
        None => Err("The backup couldn't be made. Try again.".into()),
    };
    crate::backups::note(&mut saved, &made, now);
    crate::store::save(&files, &saved);
    phone.log(if made.is_ok() {
        "backup made"
    } else {
        "backup failed"
    });
    true
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    // Android's Stop and Start: App lock's clock (crate::lifecycle)
    let listened = slint::android::init_with_event_listener(app, |e| {
        use slint::android::android_activity::{MainEvent, PollEvent};
        match e {
            PollEvent::Main(MainEvent::Stop) => crate::lifecycle(false),
            // Resume too: a new intent (the tile, a shortcut or the widget while open) comes before it
            PollEvent::Main(MainEvent::Start) | PollEvent::Main(MainEvent::Resume { .. }) => {
                crate::lifecycle(true)
            }
            _ => {}
        }
    });
    if listened.is_err() {
        return;
    }
    // the phone kept for the whole process, and told about this screen each time it starts (Plenty Core 0.12.0: a
    // screen restarted in the same process kept the first one's, so pickers and permissions did nothing)
    let Ok(phone) = ShellPhone::kept(&app2) else {
        return;
    };
    let files = phone.files();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);
    let offset = plenty_shell::zone::PhoneZone::new(&phone).offset(now);
    // the shortcuts, set from code with 0.20.4's ids so pinned ones keep working
    let _ = plenty_shell::widget::set_shortcuts(
        &phone,
        &[
            (
                "converter",
                &crate::words::w("calc_mode_converter"),
                "",
                "converter",
            ),
            ("gst", &crate::words::w("calc_mode_gst"), "", "gst"),
            ("split", &crate::words::w("calc_mode_split"), "", "split"),
        ],
    );
    if let Ok(w) = CalcWindow::new() {
        crate::run(&w, files, offset, Rc::new(Android(phone)));
        let _ = slint::ComponentHandle::run(&w);
    }
}

/// The widget's sum: its own small file; on its first draw, 0.20.4's (`shared_prefs/plenty_calculator_widget.xml`).
fn widget_sum(files: &std::path::Path) -> calc::widget::WidgetSum {
    use calc::widget::WidgetSum;
    use calc::Num;
    let path = files.join("widget.json");
    if let Ok(text) = std::fs::read_to_string(&path) {
        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&text) {
            let keys: Vec<String> = v
                .get("keys")
                .and_then(|k| serde_json::from_value(k.clone()).ok())
                .unwrap_or_default();
            return WidgetSum {
                keys: keys.into_iter().take(calc::MAX_KEYS).collect(),
                answer: v
                    .get("answer")
                    .and_then(serde_json::Value::as_f64)
                    .map(Num::from_f64),
                shown: v
                    .get("shown")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                done: v
                    .get("done")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .chars()
                    .take(2000)
                    .collect(),
                problem: None,
            };
        }
    }
    let old = files
        .parent()
        .map(|d| d.join("shared_prefs/plenty_calculator_widget.xml"));
    let prefs = old
        .and_then(|f| std::fs::read_to_string(f).ok())
        .and_then(|x| plenty_store::takeover::read_prefs(&x).ok());
    let Some(p) = prefs else {
        return WidgetSum::default();
    };
    use plenty_store::takeover::Pref;
    let keys = match p.get("keys") {
        Some(Pref::Text(s)) => serde_json::from_str::<Vec<String>>(s).unwrap_or_default(),
        _ => vec![],
    };
    let answer = match p.get("answer") {
        Some(Pref::Long(bits)) => {
            Some(Num::from_f64(f64::from_bits(*bits as u64))).filter(|n| n.f64().is_finite())
        }
        _ => None,
    };
    WidgetSum {
        keys: keys.into_iter().take(calc::MAX_KEYS).collect(),
        answer,
        shown: matches!(p.get("shown"), Some(Pref::Bool(true))),
        done: match p.get("done") {
            Some(Pref::Text(s)) => s.chars().take(2000).collect(),
            _ => String::new(),
        },
        problem: None,
    }
}

/// The home-screen widget: a tap presses a key on its own sum; Rust says what each view shows and does.
fn widget_view(
    _id: i32,
    tap: Option<&str>,
    phone: &ShellPhone,
) -> Option<plenty_shell::widget::WidgetView> {
    let files = phone.files()?;
    let mut sum = widget_sum(&files);
    if let Some(key) = tap {
        sum.press(key);
        let v = serde_json::json!({"keys": sum.keys, "answer": sum.answer.map(|a| a.f64()), "shown": sum.shown, "done": sum.done});
        let _ = std::fs::write(files.join("widget.json"), v.to_string());
    }
    // the region's marks and the grouping setting, from what the app keeps
    let saved = crate::store::load(&files);
    let country = plenty_shell::phone::country(phone).unwrap_or_else(|| "AU".into());
    let r = plenty_ui::region::Region::new(saved.shared.region.clone(), &country, None, None);
    let d = r.defaults();
    let marks = calc::region::Marks::clean(d.decimal, d.thousands);
    let grouped = saved.settings.grouping;
    let top = match sum.problem {
        Some(_) => calc::show::show(&sum.keys, grouped),
        None => sum.top(grouped),
    };
    let main = match sum.problem {
        Some(w) => crate::why(w),
        None => sum.main(grouped),
    };
    let mut v = plenty_shell::widget::WidgetView::new("calc_widget")
        .text("calc_w_sum", &marks.shown(&top))
        .text("calc_w_answer", &marks.shown(&main))
        .text("calc_w_pt", &marks.decimal.to_string())
        .open("calc_w_display", "basic");
    for (view, key) in [
        ("calc_w_0", "0"),
        ("calc_w_1", "1"),
        ("calc_w_2", "2"),
        ("calc_w_3", "3"),
        ("calc_w_4", "4"),
        ("calc_w_5", "5"),
        ("calc_w_6", "6"),
        ("calc_w_7", "7"),
        ("calc_w_8", "8"),
        ("calc_w_9", "9"),
        ("calc_w_pt", "."),
        ("calc_w_add", calc::ADD),
        ("calc_w_sub", calc::SUB),
        ("calc_w_mul", calc::MUL),
        ("calc_w_div", calc::DIV),
        ("calc_w_pct", calc::PCT),
        ("calc_w_br", "( )"),
        ("calc_w_del", "del"),
        ("calc_w_ac", "ac"),
        ("calc_w_eq", "="),
    ] {
        v = v.tap(view, key);
    }
    Some(v)
}

plenty_shell::app_hooks! {
    background: background_job,
    door: plenty_shell::defaults::door,
    notification: plenty_shell::defaults::notification,
    widget: widget_view,
}
