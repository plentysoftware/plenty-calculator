//! What the main screen shows (0.20.4's `Mode.kt` plus the handover's new tools), and Switch to's groups (handover
//! §5.3). Ids are kept: settings, shortcuts and Open in name them.

/// A mode: its id, its name, Switch to's group, and simple words search also finds it by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mode {
    /// Its id.
    pub id: &'static str,
    /// Its name.
    pub name: &'static str,
    /// Its group in Switch to.
    pub group: &'static str,
    /// Other words search finds it by.
    pub words: &'static str,
}

const fn m(id: &'static str, name: &'static str, group: &'static str, words: &'static str) -> Mode {
    Mode {
        id,
        name,
        group,
        words,
    }
}

/// Every mode, in Switch to's order.
pub const MODES: [Mode; 19] = [
    m("basic", "Basic", "Calculator", "sum add"),
    m(
        "scientific",
        "Scientific",
        "Calculator",
        "sin cos log power root",
    ),
    m(
        "converter",
        "Converter",
        "Convert",
        "units currency metric imperial",
    ),
    m("gst", "GST", "Money", "tax vat"),
    m(
        "percent",
        "Percent and discount",
        "Money",
        "sale off change",
    ),
    m("split", "Tip and split", "Money", "bill share restaurant"),
    m(
        "loan",
        "Loan and interest",
        "Money",
        "mortgage savings repayment",
    ),
    m(
        "unit_price",
        "Unit price",
        "Money",
        "cheaper shopping per kg",
    ),
    m("pay", "Pay", "Money", "wage salary hourly shift"),
    m("dates", "Date maths", "Time", "days between calendar"),
    m("time", "Time maths", "Time", "hours shift minutes"),
    m(
        "fuel",
        "Trip cost",
        "Home and travel",
        "fuel petrol car electric",
    ),
    m(
        "power",
        "Power cost",
        "Home and travel",
        "electricity kwh appliance",
    ),
    m(
        "paint",
        "Paint and materials",
        "Home and travel",
        "tiles concrete floor",
    ),
    m(
        "speed",
        "Speed, distance and time",
        "Home and travel",
        "travel pace",
    ),
    m("bases", "Number bases", "Maths", "binary hex octal"),
    m(
        "ratio",
        "Ratio and scaling",
        "Maths",
        "recipe proportion scale",
    ),
    m("stats", "Statistics", "Maths", "average mean median"),
    m(
        "equations",
        "Equations",
        "Maths",
        "solve quadratic simultaneous",
    ),
];

/// Switch to's groups, in order.
pub const GROUPS: [&str; 6] = [
    "Calculator",
    "Convert",
    "Money",
    "Time",
    "Home and travel",
    "Maths",
];

/// The mode with this id.
pub fn of(id: &str) -> Option<&'static Mode> {
    MODES.iter().find(|m| m.id == id)
}

/// Whether `id` is a mode.
pub fn is_mode(id: &str) -> bool {
    of(id).is_some()
}

/// The extra 0.20.4's shortcuts carried the mode in.
pub const OLD_EXTRA: &str = "org.plentysoftware.calculator.MODE";

/// The shortcuts (ids kept so pinned ones keep working): id, mode.
pub const SHORTCUTS: [(&str, &str); 3] = [
    ("converter", "converter"),
    ("gst", "gst"),
    ("split", "split"),
];
