package org.plentysoftware.calculator

/** What the main screen shows, picked from the menu in the top bar. */
enum class Mode(val id: String, val label: Int, val icon: Int, val section: Int) {
    BASIC("basic", R.string.calc_mode_basic, R.drawable.calc_ic_calc, CALCULATOR),
    SCIENTIFIC("scientific", R.string.calc_mode_scientific, R.drawable.calc_ic_sci, CALCULATOR),
    CONVERTER("converter", R.string.calc_mode_converter, R.drawable.calc_ic_convert, CONVERT),
    GST("gst", R.string.calc_mode_gst, R.drawable.calc_ic_gst, TOOLS),
    PERCENT("percent", R.string.calc_mode_percent, R.drawable.calc_ic_percent, TOOLS),
    SPLIT("split", R.string.calc_mode_split, R.drawable.calc_ic_split, TOOLS),
    DATES("dates", R.string.calc_mode_dates, R.drawable.calc_ic_date, TOOLS),
    LOAN("loan", R.string.calc_mode_loan, R.drawable.calc_ic_loan, TOOLS),
    UNIT_PRICE("unit_price", R.string.calc_mode_unit_price, R.drawable.calc_ic_tag, TOOLS),
    FUEL("fuel", R.string.calc_mode_fuel, R.drawable.calc_ic_fuel, TOOLS),
    BASES("bases", R.string.calc_mode_bases, R.drawable.calc_ic_bases, TOOLS);

    /** Basic or Scientific: the keys and the display. */
    val calculator get() = section == CALCULATOR

    companion object {
        const val EXTRA = "org.plentysoftware.calculator.MODE"

        fun of(id: String?) = entries.firstOrNull { it.id == id }
    }
}

private const val CALCULATOR = 0
private const val CONVERT = 1
private const val TOOLS = 2
