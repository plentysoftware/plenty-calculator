//! Everything the converter knows (0.20.4's `Units.kt`, made from it by a script so no id or factor changes):
//! groups of units, each saying how to get to the group's base unit and back. The factors are the exact legal
//! definitions where there is one. Unit and group ids are kept exactly: saved and recent conversions name them.

use std::f64::consts::PI;

use crate::num::tidy;

/// 100 × the litres in a US gallon ÷ the km in a mile: L/100 km to mpg and back.
const MPG_US: f64 = 100.0 * 3.785411784 / 1.609344;
const MPG_UK: f64 = 100.0 * 4.54609 / 1.609344;

/// How a unit gets to its group's base unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum How {
    /// That many of the base unit (1 km is 1000 m).
    Lin(f64),
    /// The other way round (km per litre against litres per 100 km): k ÷ the value; 0 has no answer.
    Recip(f64),
    /// Celsius (to kelvin).
    Celsius,
    /// Fahrenheit (to kelvin).
    Fahrenheit,
    /// Kelvin (the base).
    Kelvin,
}

/// A unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Unit {
    /// Its id (kept as 0.20.4's).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its symbol.
    pub symbol: String,
    /// How it converts.
    pub how: How,
}

impl Unit {
    fn new(id: &str, name: &str, symbol: &str, how: How) -> Unit {
        Unit {
            id: id.into(),
            name: name.into(),
            symbol: symbol.into(),
            how,
        }
    }

    /// To the base unit.
    pub fn to_base(&self, v: f64) -> f64 {
        match self.how {
            How::Lin(f) => v * f,
            How::Recip(_) if v == 0.0 => f64::NAN,
            How::Recip(k) => k / v,
            How::Celsius => v + 273.15,
            How::Fahrenheit => (v - 32.0) * 5.0 / 9.0 + 273.15,
            How::Kelvin => v,
        }
    }

    /// From the base unit.
    pub fn from_base(&self, v: f64) -> f64 {
        match self.how {
            How::Lin(f) => v / f,
            How::Recip(_) if v == 0.0 => f64::NAN,
            How::Recip(k) => k / v,
            How::Celsius => v - 273.15,
            How::Fahrenheit => (v - 273.15) * 9.0 / 5.0 + 32.0,
            How::Kelvin => v,
        }
    }
}

/// A group of units, with the pair it starts on.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    /// Its id (kept as 0.20.4's).
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its units, in the order they're listed.
    pub units: Vec<Unit>,
    /// The unit it starts from.
    pub from: String,
    /// The unit it starts to.
    pub to: String,
}

impl Group {
    /// The unit with this id.
    pub fn unit(&self, id: &str) -> Option<&Unit> {
        self.units.iter().find(|u| u.id == id)
    }
}

/// `v` in `from`, in `to`. Not a number when there's no answer (0 km/L as L/100 km). Rounded to the calculator's
/// 15 digits, so 1 inch is 2.54 cm, not 2.5400000000000005.
pub fn convert(v: f64, from: &Unit, to: &Unit) -> f64 {
    if from == to {
        return v;
    }
    let r = to.from_base(from.to_base(v));
    if r.is_finite() {
        tidy(r)
    } else {
        r
    }
}

/// The currency group's id.
pub const CURRENCY: &str = "currency";

/// Every group but currency, in the order they're listed (17).
pub fn groups() -> Vec<Group> {
    use How::*;
    vec![
        Group {
            id: "length".into(),
            name: "Length".into(),
            from: "cm".into(),
            to: "in".into(),
            units: vec![
                Unit::new("nm", "Nanometre", "nm", Lin(1e-9)),
                Unit::new("um", "Micrometre", "µm", Lin(1e-6)),
                Unit::new("mm", "Millimetre", "mm", Lin(0.001)),
                Unit::new("cm", "Centimetre", "cm", Lin(0.01)),
                Unit::new("m", "Metre", "m", Lin(1.0)),
                Unit::new("km", "Kilometre", "km", Lin(1000.0)),
                Unit::new("in", "Inch", "in", Lin(0.0254)),
                Unit::new("ft", "Foot", "ft", Lin(0.3048)),
                Unit::new("yd", "Yard", "yd", Lin(0.9144)),
                Unit::new("mi", "Mile", "mi", Lin(1609.344)),
                Unit::new("nmi", "Nautical mile", "nmi", Lin(1852.0)),
            ],
        },
        Group {
            id: "weight".into(),
            name: "Weight".into(),
            from: "kg".into(),
            to: "lb".into(),
            units: vec![
                Unit::new("mg", "Milligram", "mg", Lin(1e-6)),
                Unit::new("g", "Gram", "g", Lin(0.001)),
                Unit::new("kg", "Kilogram", "kg", Lin(1.0)),
                Unit::new("t", "Tonne", "t", Lin(1000.0)),
                Unit::new("ct", "Carat", "ct", Lin(0.0002)),
                Unit::new("oz", "Ounce", "oz", Lin(0.028349523125)),
                Unit::new("lb", "Pound", "lb", Lin(0.45359237)),
                Unit::new("st", "Stone", "st", Lin(6.35029318)),
                Unit::new("ton_us", "Short ton (US)", "ton", Lin(907.18474)),
                Unit::new("ton_uk", "Long ton (UK)", "ton", Lin(1016.0469088)),
            ],
        },
        Group {
            id: "temperature".into(),
            name: "Temperature".into(),
            from: "c".into(),
            to: "f".into(),
            units: vec![
                Unit::new("c", "Celsius", "°C", Celsius),
                Unit::new("f", "Fahrenheit", "°F", Fahrenheit),
                Unit::new("k", "Kelvin", "K", Kelvin),
            ],
        },
        Group {
            id: "volume".into(),
            name: "Volume".into(),
            from: "l".into(),
            to: "gal_us".into(),
            units: vec![
                Unit::new("ml", "Millilitre", "mL", Lin(0.001)),
                Unit::new("l", "Litre", "L", Lin(1.0)),
                Unit::new("m3", "Cubic metre", "m³", Lin(1000.0)),
                Unit::new("cm3", "Cubic centimetre", "cm³", Lin(0.001)),
                Unit::new("tsp", "Teaspoon (Australian)", "tsp", Lin(0.005)),
                Unit::new("tbsp", "Tablespoon (Australian, 20 mL)", "tbsp", Lin(0.02)),
                Unit::new("cup", "Cup (Australian, 250 mL)", "cup", Lin(0.25)),
                Unit::new("tsp_us", "Teaspoon (US)", "tsp", Lin(0.00492892159375)),
                Unit::new("tbsp_us", "Tablespoon (US)", "tbsp", Lin(0.01478676478125)),
                Unit::new("cup_us", "Cup (US)", "cup", Lin(0.2365882365)),
                Unit::new("floz_us", "Fluid ounce (US)", "fl oz", Lin(0.0295735295625)),
                Unit::new("pt_us", "Pint (US)", "pt", Lin(0.473176473)),
                Unit::new("qt_us", "Quart (US)", "qt", Lin(0.946352946)),
                Unit::new("gal_us", "Gallon (US)", "gal", Lin(3.785411784)),
                Unit::new("floz_uk", "Fluid ounce (UK)", "fl oz", Lin(0.0284130625)),
                Unit::new("pt_uk", "Pint (UK)", "pt", Lin(0.56826125)),
                Unit::new("gal_uk", "Gallon (UK)", "gal", Lin(4.54609)),
                Unit::new("in3", "Cubic inch", "in³", Lin(0.016387064)),
                Unit::new("ft3", "Cubic foot", "ft³", Lin(28.316846592)),
            ],
        },
        Group {
            id: "area".into(),
            name: "Area".into(),
            from: "m2".into(),
            to: "square".into(),
            units: vec![
                Unit::new("mm2", "Square millimetre", "mm²", Lin(1e-6)),
                Unit::new("cm2", "Square centimetre", "cm²", Lin(1e-4)),
                Unit::new("m2", "Square metre", "m²", Lin(1.0)),
                Unit::new("ha", "Hectare", "ha", Lin(1e4)),
                Unit::new("km2", "Square kilometre", "km²", Lin(1e6)),
                Unit::new("in2", "Square inch", "in²", Lin(0.00064516)),
                Unit::new("ft2", "Square foot", "ft²", Lin(0.09290304)),
                Unit::new("yd2", "Square yard", "yd²", Lin(0.83612736)),
                Unit::new(
                    "square",
                    "Square (house size, 100 ft²)",
                    "sq",
                    Lin(9.290304),
                ),
                Unit::new("acre", "Acre", "ac", Lin(4046.8564224)),
                Unit::new("mi2", "Square mile", "mi²", Lin(2589988.110336)),
            ],
        },
        Group {
            id: "speed".into(),
            name: "Speed".into(),
            from: "kmh".into(),
            to: "mph".into(),
            units: vec![
                Unit::new("mps", "Metres per second", "m/s", Lin(1.0)),
                Unit::new("kmh", "Kilometres per hour", "km/h", Lin(1.0 / 3.6)),
                Unit::new("mph", "Miles per hour", "mph", Lin(0.44704)),
                Unit::new("kn", "Knot", "kn", Lin(1852.0 / 3600.0)),
                Unit::new("fps", "Feet per second", "ft/s", Lin(0.3048)),
                Unit::new("mach", "Mach (at sea level)", "Mach", Lin(340.29)),
            ],
        },
        Group {
            id: "time".into(),
            name: "Time".into(),
            from: "h".into(),
            to: "min".into(),
            units: vec![
                Unit::new("ns", "Nanosecond", "ns", Lin(1e-9)),
                Unit::new("us", "Microsecond", "µs", Lin(1e-6)),
                Unit::new("ms", "Millisecond", "ms", Lin(0.001)),
                Unit::new("s", "Second", "s", Lin(1.0)),
                Unit::new("min", "Minute", "min", Lin(60.0)),
                Unit::new("h", "Hour", "h", Lin(3600.0)),
                Unit::new("d", "Day", "d", Lin(86400.0)),
                Unit::new("wk", "Week", "wk", Lin(604800.0)),
                Unit::new("mo", "Month (average)", "mo", Lin(2629800.0)),
                Unit::new("yr", "Year (365.25 days)", "yr", Lin(31557600.0)),
                Unit::new("dec", "Decade", "dec", Lin(315576000.0)),
                Unit::new("cen", "Century", "c", Lin(3155760000.0)),
            ],
        },
        Group {
            id: "data".into(),
            name: "Data".into(),
            from: "gb".into(),
            to: "gib".into(),
            units: vec![
                Unit::new("bit", "Bit", "bit", Lin(0.125)),
                Unit::new("kbit", "Kilobit", "kb", Lin(125.0)),
                Unit::new("mbit", "Megabit", "Mb", Lin(125000.0)),
                Unit::new("gbit", "Gigabit", "Gb", Lin(1.25e8)),
                Unit::new("b", "Byte", "B", Lin(1.0)),
                Unit::new("kb", "Kilobyte", "kB", Lin(1e3)),
                Unit::new("mb", "Megabyte", "MB", Lin(1e6)),
                Unit::new("gb", "Gigabyte", "GB", Lin(1e9)),
                Unit::new("tb", "Terabyte", "TB", Lin(1e12)),
                Unit::new("pb", "Petabyte", "PB", Lin(1e15)),
                Unit::new("kib", "Kibibyte", "KiB", Lin(1024.0)),
                Unit::new("mib", "Mebibyte", "MiB", Lin(1048576.0)),
                Unit::new("gib", "Gibibyte", "GiB", Lin(1073741824.0)),
                Unit::new("tib", "Tebibyte", "TiB", Lin(1099511627776.0)),
            ],
        },
        Group {
            id: "dataspeed".into(),
            name: "Internet speed".into(),
            from: "mbps".into(),
            to: "MBps".into(),
            units: vec![
                Unit::new("bps", "Bits per second", "bps", Lin(1.0)),
                Unit::new("kbps", "Kilobits per second", "kbps", Lin(1e3)),
                Unit::new("mbps", "Megabits per second", "Mbps", Lin(1e6)),
                Unit::new("gbps", "Gigabits per second", "Gbps", Lin(1e9)),
                Unit::new("Bps", "Bytes per second", "B/s", Lin(8.0)),
                Unit::new("kBps", "Kilobytes per second", "kB/s", Lin(8e3)),
                Unit::new("MBps", "Megabytes per second", "MB/s", Lin(8e6)),
                Unit::new("GBps", "Gigabytes per second", "GB/s", Lin(8e9)),
                Unit::new(
                    "MiBps",
                    "Mebibytes per second",
                    "MiB/s",
                    Lin(8.0 * 1048576.0),
                ),
            ],
        },
        Group {
            id: "fuel".into(),
            name: "Fuel use".into(),
            from: "l100".into(),
            to: "mpg_us".into(),
            units: vec![
                Unit::new("l100", "Litres per 100 km", "L/100 km", Lin(1.0)),
                Unit::new("kml", "Kilometres per litre", "km/L", Recip(100.0)),
                Unit::new("mpg_us", "Miles per gallon (US)", "mpg", Recip(MPG_US)),
                Unit::new("mpg_uk", "Miles per gallon (UK)", "mpg", Recip(MPG_UK)),
            ],
        },
        Group {
            id: "power".into(),
            name: "Power".into(),
            from: "kw".into(),
            to: "hp".into(),
            units: vec![
                Unit::new("w", "Watt", "W", Lin(1.0)),
                Unit::new("kw", "Kilowatt", "kW", Lin(1e3)),
                Unit::new("mw", "Megawatt", "MW", Lin(1e6)),
                Unit::new("hp", "Horsepower", "hp", Lin(745.699_871_582_270_2)),
                Unit::new("ps", "Metric horsepower", "PS", Lin(735.49875)),
                Unit::new("btuh", "BTU per hour", "BTU/h", Lin(0.29307107017222)),
                Unit::new("kcalh", "Kilocalories per hour", "kcal/h", Lin(1.163)),
            ],
        },
        Group {
            id: "energy".into(),
            name: "Energy".into(),
            from: "kj".into(),
            to: "kcal".into(),
            units: vec![
                Unit::new("j", "Joule", "J", Lin(1.0)),
                Unit::new("kj", "Kilojoule", "kJ", Lin(1e3)),
                Unit::new("mj", "Megajoule", "MJ", Lin(1e6)),
                Unit::new("cal", "Calorie", "cal", Lin(4.184)),
                Unit::new("kcal", "Kilocalorie (food Calorie)", "kcal", Lin(4184.0)),
                Unit::new("wh", "Watt hour", "Wh", Lin(3600.0)),
                Unit::new("kwh", "Kilowatt hour", "kWh", Lin(3.6e6)),
                Unit::new("btu", "BTU", "BTU", Lin(1055.05585262)),
                Unit::new("ftlb", "Foot-pound", "ft·lbf", Lin(1.3558179483314004)),
                Unit::new("ev", "Electronvolt", "eV", Lin(1.602176634e-19)),
            ],
        },
        Group {
            id: "pressure".into(),
            name: "Pressure".into(),
            from: "kpa".into(),
            to: "psi".into(),
            units: vec![
                Unit::new("pa", "Pascal", "Pa", Lin(1.0)),
                Unit::new("hpa", "Hectopascal (millibar)", "hPa", Lin(100.0)),
                Unit::new("kpa", "Kilopascal", "kPa", Lin(1e3)),
                Unit::new("mpa", "Megapascal", "MPa", Lin(1e6)),
                Unit::new("bar", "Bar", "bar", Lin(1e5)),
                Unit::new("atm", "Atmosphere", "atm", Lin(101325.0)),
                Unit::new("psi", "Pounds per square inch", "psi", Lin(6894.757293168)),
                Unit::new("mmhg", "Millimetres of mercury", "mmHg", Lin(133.322387415)),
                Unit::new("inhg", "Inches of mercury", "inHg", Lin(3386.389)),
                Unit::new("torr", "Torr", "Torr", Lin(101325.0 / 760.0)),
            ],
        },
        Group {
            id: "angle".into(),
            name: "Angle".into(),
            from: "deg".into(),
            to: "rad".into(),
            units: vec![
                Unit::new("deg", "Degree", "°", Lin(PI / 180.0)),
                Unit::new("rad", "Radian", "rad", Lin(1.0)),
                Unit::new("grad", "Gradian", "grad", Lin(PI / 200.0)),
                Unit::new("arcmin", "Arcminute", "′", Lin(PI / 10800.0)),
                Unit::new("arcsec", "Arcsecond", "″", Lin(PI / 648000.0)),
                Unit::new("turn", "Turn", "turn", Lin(2.0 * PI)),
            ],
        },
        Group {
            id: "force".into(),
            name: "Force".into(),
            from: "n".into(),
            to: "lbf".into(),
            units: vec![
                Unit::new("n", "Newton", "N", Lin(1.0)),
                Unit::new("kn", "Kilonewton", "kN", Lin(1e3)),
                Unit::new("dyn", "Dyne", "dyn", Lin(1e-5)),
                Unit::new("kgf", "Kilogram-force", "kgf", Lin(9.80665)),
                Unit::new("lbf", "Pound-force", "lbf", Lin(4.4482216152605)),
            ],
        },
        Group {
            id: "torque".into(),
            name: "Torque".into(),
            from: "nm".into(),
            to: "lbft".into(),
            units: vec![
                Unit::new("nm", "Newton metre", "N·m", Lin(1.0)),
                Unit::new("knm", "Kilonewton metre", "kN·m", Lin(1e3)),
                Unit::new("kgfm", "Kilogram-force metre", "kgf·m", Lin(9.80665)),
                Unit::new("lbft", "Pound-foot", "lbf·ft", Lin(1.3558179483314004)),
                Unit::new("lbin", "Pound-inch", "lbf·in", Lin(0.1129848290276167)),
            ],
        },
        Group {
            id: "frequency".into(),
            name: "Frequency".into(),
            from: "hz".into(),
            to: "rpm".into(),
            units: vec![
                Unit::new("hz", "Hertz", "Hz", Lin(1.0)),
                Unit::new("khz", "Kilohertz", "kHz", Lin(1e3)),
                Unit::new("mhz", "Megahertz", "MHz", Lin(1e6)),
                Unit::new("ghz", "Gigahertz", "GHz", Lin(1e9)),
                Unit::new("rpm", "Revolutions per minute", "rpm", Lin(1.0 / 60.0)),
            ],
        },
    ]
}

/// The group with this id (not currency).
pub fn group(id: &str) -> Option<Group> {
    groups().into_iter().find(|g| g.id == id)
}

/// Currency as a group: `rates` are how many of each currency one euro buys; `names` gives a code's name.
pub fn currency(
    rates: &std::collections::BTreeMap<String, f64>,
    names: impl Fn(&str) -> String,
    from: &str,
    to: &str,
) -> Group {
    let units = rates
        .iter()
        .map(|(code, per_euro)| Unit::new(code, &names(code), code, How::Lin(1.0 / per_euro)))
        .collect();
    Group {
        id: CURRENCY.into(),
        name: "Currency".into(),
        units,
        from: from.into(),
        to: to.into(),
    }
}
