package org.plentysoftware.calculator

import kotlin.math.PI

/**
 * Everything the converter knows: groups of units (Length, Weight...), each unit saying how to get to the group's
 * base unit and back. Most are a plain factor; temperature and fuel use need sums of their own. The factors are the
 * exact legal definitions where there is one (an inch is exactly 25.4 mm, a pound exactly 0.45359237 kg).
 *
 * English only, like the rest of the family, so the names live here rather than in strings.xml, where the unit
 * tests can check every one.
 */
object Units {
    class Unit(
        val id: String,
        val name: String,
        val symbol: String,
        private val toBaseFn: (Double) -> Double,
        private val fromBaseFn: (Double) -> Double,
    ) {
        fun toBase(v: Double) = toBaseFn(v)
        fun fromBase(v: Double) = fromBaseFn(v)
    }

    class Group(val id: String, val name: String, val units: List<Unit>, val from: String, val to: String) {
        fun unit(id: String?) = units.firstOrNull { it.id == id }
    }

    /** A unit that's [factor] of the base unit (1 km is 1000 m). */
    private fun lin(id: String, name: String, symbol: String, factor: Double) = Unit(id, name, symbol, { it * factor }, { it / factor })

    /** A unit that goes the other way (km per litre, against litres per 100 km): [k] ÷ the value. 0 has no answer. */
    private fun recip(id: String, name: String, symbol: String, k: Double) = Unit(id, name, symbol, { if (it == 0.0) Double.NaN else k / it }, { if (it == 0.0) Double.NaN else k / it })

    /**
     * [v] in [from], in [to]. NaN when there's no answer (0 km/L as L/100 km). Rounded to the calculator's 15 digits,
     * so 1 inch is 2.54 cm, not 2.5400000000000005.
     */
    fun convert(v: Double, from: Unit, to: Unit): Double {
        if (from === to) return v
        val r = to.fromBase(from.toBase(v))
        return if (r.isNaN() || r.isInfinite()) r else Calc.tidy(r)
    }

    val LENGTH = Group(
        "length", "Length", listOf(
            lin("nm", "Nanometre", "nm", 1e-9),
            lin("um", "Micrometre", "µm", 1e-6),
            lin("mm", "Millimetre", "mm", 0.001),
            lin("cm", "Centimetre", "cm", 0.01),
            lin("m", "Metre", "m", 1.0),
            lin("km", "Kilometre", "km", 1000.0),
            lin("in", "Inch", "in", 0.0254),
            lin("ft", "Foot", "ft", 0.3048),
            lin("yd", "Yard", "yd", 0.9144),
            lin("mi", "Mile", "mi", 1609.344),
            lin("nmi", "Nautical mile", "nmi", 1852.0),
        ), "cm", "in"
    )

    val WEIGHT = Group(
        "weight", "Weight", listOf(
            lin("mg", "Milligram", "mg", 1e-6),
            lin("g", "Gram", "g", 0.001),
            lin("kg", "Kilogram", "kg", 1.0),
            lin("t", "Tonne", "t", 1000.0),
            lin("ct", "Carat", "ct", 0.0002),
            lin("oz", "Ounce", "oz", 0.028349523125),
            lin("lb", "Pound", "lb", 0.45359237),
            lin("st", "Stone", "st", 6.35029318),
            lin("ton_us", "Short ton (US)", "ton", 907.18474),
            lin("ton_uk", "Long ton (UK)", "ton", 1016.0469088),
        ), "kg", "lb"
    )

    val TEMPERATURE = Group(
        "temperature", "Temperature", listOf(
            Unit("c", "Celsius", "°C", { it + 273.15 }, { it - 273.15 }),
            Unit("f", "Fahrenheit", "°F", { (it - 32) * 5 / 9 + 273.15 }, { (it - 273.15) * 9 / 5 + 32 }),
            Unit("k", "Kelvin", "K", { it }, { it }),
        ), "c", "f"
    )

    val VOLUME = Group(
        "volume", "Volume", listOf(
            lin("ml", "Millilitre", "mL", 0.001),
            lin("l", "Litre", "L", 1.0),
            lin("m3", "Cubic metre", "m³", 1000.0),
            lin("cm3", "Cubic centimetre", "cm³", 0.001),
            lin("tsp", "Teaspoon (Australian)", "tsp", 0.005),
            lin("tbsp", "Tablespoon (Australian, 20 mL)", "tbsp", 0.02),
            lin("cup", "Cup (Australian, 250 mL)", "cup", 0.25),
            lin("tsp_us", "Teaspoon (US)", "tsp", 0.00492892159375),
            lin("tbsp_us", "Tablespoon (US)", "tbsp", 0.01478676478125),
            lin("cup_us", "Cup (US)", "cup", 0.2365882365),
            lin("floz_us", "Fluid ounce (US)", "fl oz", 0.0295735295625),
            lin("pt_us", "Pint (US)", "pt", 0.473176473),
            lin("qt_us", "Quart (US)", "qt", 0.946352946),
            lin("gal_us", "Gallon (US)", "gal", 3.785411784),
            lin("floz_uk", "Fluid ounce (UK)", "fl oz", 0.0284130625),
            lin("pt_uk", "Pint (UK)", "pt", 0.56826125),
            lin("gal_uk", "Gallon (UK)", "gal", 4.54609),
            lin("in3", "Cubic inch", "in³", 0.016387064),
            lin("ft3", "Cubic foot", "ft³", 28.316846592),
        ), "l", "gal_us"
    )

    val AREA = Group(
        "area", "Area", listOf(
            lin("mm2", "Square millimetre", "mm²", 1e-6),
            lin("cm2", "Square centimetre", "cm²", 1e-4),
            lin("m2", "Square metre", "m²", 1.0),
            lin("ha", "Hectare", "ha", 1e4),
            lin("km2", "Square kilometre", "km²", 1e6),
            lin("in2", "Square inch", "in²", 0.00064516),
            lin("ft2", "Square foot", "ft²", 0.09290304),
            lin("yd2", "Square yard", "yd²", 0.83612736),
            lin("square", "Square (house size, 100 ft²)", "sq", 9.290304),
            lin("acre", "Acre", "ac", 4046.8564224),
            lin("mi2", "Square mile", "mi²", 2589988.110336),
        ), "m2", "square"
    )

    val SPEED = Group(
        "speed", "Speed", listOf(
            lin("mps", "Metres per second", "m/s", 1.0),
            lin("kmh", "Kilometres per hour", "km/h", 1 / 3.6),
            lin("mph", "Miles per hour", "mph", 0.44704),
            lin("kn", "Knot", "kn", 1852.0 / 3600),
            lin("fps", "Feet per second", "ft/s", 0.3048),
            lin("mach", "Mach (at sea level)", "Mach", 340.29),
        ), "kmh", "mph"
    )

    val TIME = Group(
        "time", "Time", listOf(
            lin("ns", "Nanosecond", "ns", 1e-9),
            lin("us", "Microsecond", "µs", 1e-6),
            lin("ms", "Millisecond", "ms", 0.001),
            lin("s", "Second", "s", 1.0),
            lin("min", "Minute", "min", 60.0),
            lin("h", "Hour", "h", 3600.0),
            lin("d", "Day", "d", 86400.0),
            lin("wk", "Week", "wk", 604800.0),
            lin("mo", "Month (average)", "mo", 2629800.0),
            lin("yr", "Year (365.25 days)", "yr", 31557600.0),
            lin("dec", "Decade", "dec", 315576000.0),
            lin("cen", "Century", "c", 3155760000.0),
        ), "h", "min"
    )

    val DATA = Group(
        "data", "Data", listOf(
            lin("bit", "Bit", "bit", 0.125),
            lin("kbit", "Kilobit", "kb", 125.0),
            lin("mbit", "Megabit", "Mb", 125000.0),
            lin("gbit", "Gigabit", "Gb", 1.25e8),
            lin("b", "Byte", "B", 1.0),
            lin("kb", "Kilobyte", "kB", 1e3),
            lin("mb", "Megabyte", "MB", 1e6),
            lin("gb", "Gigabyte", "GB", 1e9),
            lin("tb", "Terabyte", "TB", 1e12),
            lin("pb", "Petabyte", "PB", 1e15),
            lin("kib", "Kibibyte", "KiB", 1024.0),
            lin("mib", "Mebibyte", "MiB", 1048576.0),
            lin("gib", "Gibibyte", "GiB", 1073741824.0),
            lin("tib", "Tebibyte", "TiB", 1099511627776.0),
        ), "gb", "gib"
    )

    val DATA_SPEED = Group(
        "dataspeed", "Internet speed", listOf(
            lin("bps", "Bits per second", "bps", 1.0),
            lin("kbps", "Kilobits per second", "kbps", 1e3),
            lin("mbps", "Megabits per second", "Mbps", 1e6),
            lin("gbps", "Gigabits per second", "Gbps", 1e9),
            lin("Bps", "Bytes per second", "B/s", 8.0),
            lin("kBps", "Kilobytes per second", "kB/s", 8e3),
            lin("MBps", "Megabytes per second", "MB/s", 8e6),
            lin("GBps", "Gigabytes per second", "GB/s", 8e9),
            lin("MiBps", "Mebibytes per second", "MiB/s", 8 * 1048576.0),
        ), "mbps", "MBps"
    )

    /** 100 × the litres in a US gallon ÷ the km in a mile: L/100 km to mpg and back. */
    private const val MPG_US = 100 * 3.785411784 / 1.609344
    private const val MPG_UK = 100 * 4.54609 / 1.609344

    val FUEL = Group(
        "fuel", "Fuel use", listOf(
            lin("l100", "Litres per 100 km", "L/100 km", 1.0),
            recip("kml", "Kilometres per litre", "km/L", 100.0),
            recip("mpg_us", "Miles per gallon (US)", "mpg", MPG_US),
            recip("mpg_uk", "Miles per gallon (UK)", "mpg", MPG_UK),
        ), "l100", "mpg_us"
    )

    val POWER = Group(
        "power", "Power", listOf(
            lin("w", "Watt", "W", 1.0),
            lin("kw", "Kilowatt", "kW", 1e3),
            lin("mw", "Megawatt", "MW", 1e6),
            lin("hp", "Horsepower", "hp", 745.69987158227022),
            lin("ps", "Metric horsepower", "PS", 735.49875),
            lin("btuh", "BTU per hour", "BTU/h", 0.29307107017222),
            lin("kcalh", "Kilocalories per hour", "kcal/h", 1.163),
        ), "kw", "hp"
    )

    val ENERGY = Group(
        "energy", "Energy", listOf(
            lin("j", "Joule", "J", 1.0),
            lin("kj", "Kilojoule", "kJ", 1e3),
            lin("mj", "Megajoule", "MJ", 1e6),
            lin("cal", "Calorie", "cal", 4.184),
            lin("kcal", "Kilocalorie (food Calorie)", "kcal", 4184.0),
            lin("wh", "Watt hour", "Wh", 3600.0),
            lin("kwh", "Kilowatt hour", "kWh", 3.6e6),
            lin("btu", "BTU", "BTU", 1055.05585262),
            lin("ftlb", "Foot-pound", "ft·lbf", 1.3558179483314004),
            lin("ev", "Electronvolt", "eV", 1.602176634e-19),
        ), "kj", "kcal"
    )

    val PRESSURE = Group(
        "pressure", "Pressure", listOf(
            lin("pa", "Pascal", "Pa", 1.0),
            lin("hpa", "Hectopascal (millibar)", "hPa", 100.0),
            lin("kpa", "Kilopascal", "kPa", 1e3),
            lin("mpa", "Megapascal", "MPa", 1e6),
            lin("bar", "Bar", "bar", 1e5),
            lin("atm", "Atmosphere", "atm", 101325.0),
            lin("psi", "Pounds per square inch", "psi", 6894.757293168),
            lin("mmhg", "Millimetres of mercury", "mmHg", 133.322387415),
            lin("inhg", "Inches of mercury", "inHg", 3386.389),
            lin("torr", "Torr", "Torr", 101325.0 / 760),
        ), "kpa", "psi"
    )

    val ANGLE = Group(
        "angle", "Angle", listOf(
            lin("deg", "Degree", "°", PI / 180),
            lin("rad", "Radian", "rad", 1.0),
            lin("grad", "Gradian", "grad", PI / 200),
            lin("arcmin", "Arcminute", "′", PI / 10800),
            lin("arcsec", "Arcsecond", "″", PI / 648000),
            lin("turn", "Turn", "turn", 2 * PI),
        ), "deg", "rad"
    )

    val FORCE = Group(
        "force", "Force", listOf(
            lin("n", "Newton", "N", 1.0),
            lin("kn", "Kilonewton", "kN", 1e3),
            lin("dyn", "Dyne", "dyn", 1e-5),
            lin("kgf", "Kilogram-force", "kgf", 9.80665),
            lin("lbf", "Pound-force", "lbf", 4.4482216152605),
        ), "n", "lbf"
    )

    val TORQUE = Group(
        "torque", "Torque", listOf(
            lin("nm", "Newton metre", "N·m", 1.0),
            lin("knm", "Kilonewton metre", "kN·m", 1e3),
            lin("kgfm", "Kilogram-force metre", "kgf·m", 9.80665),
            lin("lbft", "Pound-foot", "lbf·ft", 1.3558179483314004),
            lin("lbin", "Pound-inch", "lbf·in", 0.1129848290276167),
        ), "nm", "lbft"
    )

    val FREQUENCY = Group(
        "frequency", "Frequency", listOf(
            lin("hz", "Hertz", "Hz", 1.0),
            lin("khz", "Kilohertz", "kHz", 1e3),
            lin("mhz", "Megahertz", "MHz", 1e6),
            lin("ghz", "Gigahertz", "GHz", 1e9),
            lin("rpm", "Revolutions per minute", "rpm", 1.0 / 60),
        ), "hz", "rpm"
    )

    const val CURRENCY = "currency"

    /** Every group but currency (which comes from the downloaded rates; see [Rates]), in the order they're listed. */
    val GROUPS = listOf(LENGTH, WEIGHT, TEMPERATURE, VOLUME, AREA, SPEED, TIME, DATA, DATA_SPEED, FUEL, POWER, ENERGY, PRESSURE, ANGLE, FORCE, TORQUE, FREQUENCY)

    fun group(id: String?) = GROUPS.firstOrNull { it.id == id }

    /** Currency as a group: [rates] are how many of each currency one euro buys. [names] gives a code's name. */
    fun currency(rates: Map<String, Double>, names: (String) -> String, from: String, to: String): Group {
        val units = rates.entries.sortedBy { it.key }.map { (code, perEuro) -> lin(code, names(code), code, 1 / perEuro) }
        return Group(CURRENCY, "Currency", units, from, to)
    }
}
