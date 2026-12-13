//! On Android: the app's start, the shell's hooks, and the phone's side of [`crate::Phone`].

use std::rc::Rc;

use plenty_shell::phone::Phone as ShellPhone;
use plenty_sync::calendar_bridge::Zone;

use crate::CalcWindow;

struct Android(ShellPhone);

impl crate::Phone for Android {
    fn opened_at(&self) -> Option<String> {
        // 0.20.4's pinned shortcuts carry the mode in their own extra
        plenty_shell::widget::opened_at(&self.0, &[calc::modes::OLD_EXTRA])
    }
    fn open_link(&self, url: &str) {
        let _ = plenty_shell::files::open_link(&self.0, url);
    }
    fn copy(&self, text: &str) {
        let _ = plenty_shell::files::copy_text(&self.0, "Plenty Calculator", text);
    }
    fn paste(&self) -> Option<String> {
        plenty_shell::files::paste_text(&self.0)
    }
    fn tick(&self) {
        plenty_shell::files::tick(&self.0);
    }
    fn pick_date(
        &self,
        now: (i32, u32, u32),
        then: Box<dyn FnOnce(Option<(i32, u32, u32)>) + Send>,
    ) {
        let _ = plenty_shell::pickers::date(&self.0, now, then);
    }
}

// The name android-activity's NativeActivity looks for (reviewed: it only starts the app).
#[allow(unsafe_code)]
#[no_mangle]
fn android_main(app: slint::android::AndroidApp) {
    let app2 = app.clone();
    if slint::android::init(app).is_err() {
        return;
    }
    let Ok(phone) = ShellPhone::from_app(&app2) else {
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

plenty_shell::app_hooks! {
    background: plenty_shell::defaults::background,
    door: plenty_shell::defaults::door,
    notification: plenty_shell::defaults::notification,
}
