//! Backups (new in 0.21.0, the shared Backups page): the Export everything file into a folder the person picked,
//! daily (the default) or weekly or on Back up now, locked with the backup password when one is set, the newest 7
//! kept a day or 4 a week unless the person chose (Plenty Core 0.11.0). This
//! phone's own: the folder and when, in `own.fields`; the password sealed by the Keystore (plenty-shell's `secret`).

use plenty_backup::schedule::{self, Every};
use plenty_ui::settings::{self, Page};

use crate::store::Saved;

/// The backups' kind in their names: `plenty-calculator-2026-12-13-1600.plenty`.
pub const KIND: &str = "calculator";
/// The background job's name.
pub const JOB: &str = "backup";

const TREE: &str = "backup_tree";
const EVERY: &str = "backup_every";
const LAST: &str = "backup_last";
const PROBLEM: &str = "backup_problem";
const KEEP: &str = "backup_keep";

fn field(saved: &Saved, key: &str) -> Option<String> {
    saved.own.fields.get(key).filter(|v| !v.is_empty()).cloned()
}

/// The picked folder's address.
pub fn tree(saved: &Saved) -> Option<String> {
    field(saved, TREE)
}

/// How often: OFF, DAILY or WEEKLY (daily until the person chose, once a folder is picked).
pub fn every(saved: &Saved) -> String {
    field(saved, EVERY).unwrap_or_else(|| "DAILY".into())
}

/// How many backups stay in the folder: the person's choice, else 7 a day or 4 a week.
pub fn keep(saved: &Saved) -> usize {
    schedule::default_keep(
        Every::from_name(&every(saved)),
        field(saved, KEEP).and_then(|v| v.parse().ok()),
    )
}

/// How many to keep, from the page's choice.
pub fn set_keep(saved: &mut Saved, n: i64) {
    saved.own.fields.insert(KEEP.into(), n.clamp(1, 100).to_string());
}

/// A picked folder's name, from its address (`…/tree/primary%3ADocuments%2FBackups` is "Backups").
pub fn folder_name(tree: &str) -> String {
    let id = tree.rsplit('/').next().unwrap_or(tree);
    let id = id
        .replace("%3A", ":")
        .replace("%2F", "/")
        .replace("%20", " ");
    let name = id.rsplit(['/', ':']).find(|s| !s.is_empty()).unwrap_or("");
    if name.is_empty() || name == "primary" {
        "Phone storage".into()
    } else {
        name.to_string()
    }
}

/// The Backups page.
pub fn page(saved: &Saved, password: bool, now: i64) -> Page {
    settings::backups(&settings::Backups {
        folder: tree(saved).map(|t| folder_name(&t)),
        every: every(saved),
        password,
        joined: false,
        to_connect: false,
        last: field(saved, LAST).and_then(|v| v.parse().ok()).unwrap_or(0),
        now,
        // a problem means something only once there's a folder (an old one stays hidden until then)
        problem: tree(saved).and(field(saved, PROBLEM)),
        keep: keep(saved),
    })
}

/// The folder picked.
pub fn set_tree(saved: &mut Saved, tree: &str) {
    saved.own.fields.insert(TREE.into(), tree.into());
    saved.own.fields.remove(PROBLEM);
}

/// How often, from the page's choice.
pub fn set_every(saved: &mut Saved, v: &str) {
    saved.own.fields.insert(EVERY.into(), v.into());
}

/// Whether a scheduled backup is due now.
pub fn due(saved: &Saved, now: i64) -> bool {
    let last = field(saved, LAST).and_then(|v| v.parse().ok()).unwrap_or(0);
    tree(saved).is_some() && schedule::due(Every::from_name(&every(saved)), last, now)
}

/// Notes how a backup went: when, or its problem in plain words.
pub fn note(saved: &mut Saved, made: &Result<String, String>, now: i64) {
    match made {
        Ok(_) => {
            saved.own.fields.insert(LAST.into(), now.to_string());
            saved.own.fields.remove(PROBLEM);
        }
        Err(e) => {
            saved.own.fields.insert(PROBLEM.into(), e.clone());
        }
    }
}

/// The backup's file and its export name: the Export everything file.
pub fn export(saved: &Saved, local: &str, now: i64) -> Option<(Vec<u8>, String)> {
    let day = local.get(..10).unwrap_or(local);
    crate::everything::export(saved, local, now).map(|b| (b, crate::everything::file_name(day)))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn folder_names() {
        assert_eq!(folder_name("content://com.android.externalstorage.documents/tree/primary%3ADocuments%2FBackups"), "Backups");
        assert_eq!(
            folder_name("content://com.android.externalstorage.documents/tree/primary%3A"),
            "Phone storage"
        );
    }

    #[test]
    fn due_only_with_a_folder() {
        let mut s = Saved::default();
        set_every(&mut s, "DAILY");
        assert!(!due(&s, 10 * schedule::DAY));
        set_tree(&mut s, "content://x/tree/primary%3AB");
        assert!(due(&s, 10 * schedule::DAY));
        note(&mut s, &Ok("x".into()), 10 * schedule::DAY);
        assert!(!due(&s, 10 * schedule::DAY + 1000));
    }
}
