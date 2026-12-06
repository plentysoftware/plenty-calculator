package org.plentysoftware.calculator

import android.content.Context
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Plenty Calculator's own settings. */
class CalcPrefs(context: Context) {
    private val p = context.getSharedPreferences(FILE, Context.MODE_PRIVATE)

    /**
     * Your data that isn't a setting (the memory number, saved and recent conversions): kept apart, so Reset all
     * settings leaves them alone. They travel with History in Your data's export and Move (CalcData).
     */
    private val d = context.getSharedPreferences(DATA_FILE, Context.MODE_PRIVATE)

    var degrees: Boolean
        get() = p.getBoolean("degrees", true)
        set(v) = p.edit().putBoolean("degrees", v).apply()

    /** Decimal places to show: -1 is as many as it needs. */
    var places: Int
        // a settings file can't ask for more than the Places setting offers
        get() = p.getInt("places", -1).coerceIn(-1, 10)
        set(v) = p.edit().putInt("places", v).apply()

    var grouping: Boolean
        get() = p.getBoolean("grouping", true)
        set(v) = p.edit().putBoolean("grouping", v).apply()

    var vibrate: Boolean
        get() = p.getBoolean("vibrate", true)
        set(v) = p.edit().putBoolean("vibrate", v).apply()

    var keepHistory: Boolean
        get() = p.getBoolean("keep_history", true)
        set(v) = p.edit().putBoolean("keep_history", v).apply()

    /** The mode on screen (Basic, Scientific, Converter or a tool), so the app opens where it was left. */
    var mode: Mode
        get() = Mode.of(p.getString("mode", null)) ?: if (p.getBoolean("scientific", false)) Mode.SCIENTIFIC else Mode.BASIC
        set(v) = p.edit().putString("mode", v.id).apply()

    /** What the app opens in: [START_LAST] (where you left it) or a mode's id. */
    var startIn: String
        get() = p.getString("start_in", START_LAST)!!
        set(v) = p.edit().putString("start_in", v).apply()

    /** The mode to open in, by the Start in setting. */
    val startMode: Mode get() = if (startIn == START_LAST) mode else Mode.of(startIn) ?: mode

    /** Answers shown as fractions when they are one (0.75 as 3/4). */
    var fractions: Boolean
        get() = p.getBoolean("fractions", false)
        set(v) = p.edit().putBoolean("fractions", v).apply()

    /** Fractions over 1 as 1 1/2 (mixed) rather than 3/2. */
    var mixed: Boolean
        get() = p.getBoolean("mixed", true)
        set(v) = p.edit().putBoolean("mixed", v).apply()

    /** The memory keys' number (M+, M−, MR, MC); NaN when memory is empty. */
    var memory: Double
        get() = java.lang.Double.longBitsToDouble(d.getLong("memory", java.lang.Double.doubleToRawLongBits(Double.NaN)))
        set(v) = d.edit().putLong("memory", java.lang.Double.doubleToRawLongBits(v)).apply()

    val hasMemory get() = !memory.isNaN()

    /** GST (or VAT) rate, in percent. Australia's is 10%. */
    var gstRate: Double
        get() = p.getString("gst_rate", null)?.toDoubleOrNull()?.takeIf { it in 0.0..100.0 } ?: 10.0
        set(v) = p.edit().putString("gst_rate", v.toString()).apply()

    /** Fuel prices typed in cents a litre (189.9) rather than dollars (1.899), as servos show them. */
    var fuelCents: Boolean
        get() = p.getBoolean("fuel_cents", true)
        set(v) = p.edit().putBoolean("fuel_cents", v).apply()

    /** Currency: [CURRENCY_ASK] until it's first opened, then on or off. */
    var currency: Int
        get() = p.getInt("currency", CURRENCY_ASK)
        set(v) = p.edit().putInt("currency", v).apply()

    /** A tool's or the converter's typed values, kept between visits. */
    fun field(key: String, default: String = ""): String = p.getString("f_$key", default) ?: default
    fun setField(key: String, v: String) = p.edit().putString("f_$key", v).apply()

    /** Saved and recent conversions, as "group|from|to". */
    var saved: List<String>
        get() = list("saved")
        set(v) = setList("saved", v)
    var recent: List<String>
        get() = list("recent")
        set(v) = setList("recent", v)

    private fun list(k: String): List<String> = try {
        d.getString(k, null)?.let { s -> JSONArray(s).let { a -> (0 until a.length()).map { a.getString(it) } } } ?: emptyList()
    } catch (_: Exception) {
        emptyList()
    }

    private fun setList(k: String, v: List<String>) = d.edit().putString(k, JSONArray(v).toString()).apply()

    companion object {
        const val FILE = "plenty_calculator"
        const val DATA_FILE = "plenty_calculator_data"

        /**
         * Before 0.20.0 the memory number and saved and recent conversions were in the settings file: moved once to
         * [DATA_FILE], so Reset all settings and settings files leave them alone.
         */
        fun moveData(c: Context) {
            val p = c.getSharedPreferences(FILE, Context.MODE_PRIVATE)
            val keys = listOf("memory", "saved", "recent").filter { p.contains(it) }
            if (keys.isEmpty()) return
            val d = c.getSharedPreferences(DATA_FILE, Context.MODE_PRIVATE)
            val e = d.edit()
            keys.filterNot { d.contains(it) }.forEach { k ->
                when (val v = p.all[k]) {
                    is Long -> e.putLong(k, v)
                    is String -> e.putString(k, v)
                }
            }
            e.commit()
            p.edit().apply { keys.forEach { remove(it) } }.commit()
        }
        const val START_LAST = "last"
        const val CURRENCY_ASK = 0
        const val CURRENCY_ON = 1
        const val CURRENCY_OFF = 2

        /**
         * What's in [FILE] that's about this phone, not a setting: the mode on screen, the sum on screen and its answer,
         * what's typed in the converter's and tools' boxes ("f_..."), and the old Scientific switch. They stay on this
         * phone: never in a settings file, Move to a new phone or Export everything, and never taken from one (CalcApp).
         */
        val PHONE_ONLY = arrayOf("mode", "keys", "ans", "scientific", "f_*")

        /** Every setting you can change, with its default (its kind too), for settings files and Move (CalcApp). */
        val DEFAULTS: Map<String, Any> = mapOf(
            "degrees" to true,
            "places" to -1,
            "grouping" to true,
            "vibrate" to true,
            "keep_history" to true,
            "start_in" to START_LAST,
            "fractions" to false,
            "mixed" to true,
            "gst_rate" to "10.0",
            "fuel_cents" to true,
            "currency" to CURRENCY_ASK,
        )
    }

    /** The sum on screen when the app was left, so it's still there next time. */
    var keys: List<String>
        get() = p.getString("keys", null)?.let { s -> JSONArray(s).let { a -> (0 until a.length()).map { a.getString(it) } } } ?: emptyList()
        set(v) = p.edit().putString("keys", JSONArray(v).toString()).apply()

    var ans: Double
        get() = java.lang.Double.longBitsToDouble(p.getLong("ans", 0))
        set(v) = p.edit().putLong("ans", java.lang.Double.doubleToRawLongBits(v)).apply()

    val placesOrNull get() = places.takeIf { it >= 0 }
}

/** Past sums, newest first (up to [MAX]), kept on this phone only. */
object CalcHistory {
    const val MAX = 200

    class Entry(val sum: String, val keys: List<String>, val answer: Double, val at: Long, val pinned: Boolean = false)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_calculator_history", Context.MODE_PRIVATE)

    fun all(c: Context): List<Entry> = try {
        val a = JSONArray(prefs(c).getString("list", "[]"))
        // one bad entry is skipped, not the whole history
        (0 until a.length()).mapNotNull { i -> a.optJSONObject(i)?.let(::entry) }
    } catch (_: Exception) {
        emptyList()
    }

    /** The longest sum kept (as it reads on screen); a real one is far shorter. */
    private const val MAX_SUM = 2000

    /**
     * An entry from saved or imported JSON, or null if it isn't a usable one: a sum to show, a real answer (not
     * missing, not infinite), and no more keys than a sum can have.
     */
    fun entry(o: JSONObject): Entry? = try {
        val sum = o.optString("sum", "")
        val answer = if (o.has("answer")) o.getDouble("answer") else Double.NaN
        val k = o.optJSONArray("keys")
        val keys = if (k == null) emptyList() else (0 until k.length()).map { k.getString(it) }
        val at = o.optLong("at", 0L).coerceAtLeast(0L)
        val pinned = o.optBoolean("pinned", false)
        if (sum.isBlank() || sum.length > MAX_SUM || answer.isNaN() || answer.isInfinite() || keys.size > Calc.MAX_KEYS || keys.any { it.length > 8 }) null
        else Entry(sum, keys, answer, at, pinned)
    } catch (_: Exception) {
        null
    }

    fun add(c: Context, e: Entry) {
        if (!CalcPrefs(c).keepHistory) return
        val old = all(c)
        // the same sum again moves to the top, keeping its pin
        val pinned = old.any { it.sum == e.sum && it.answer == e.answer && it.pinned }
        save(c, listOf(Entry(e.sum, e.keys, e.answer, e.at, pinned)) + old.filterNot { it.sum == e.sum && it.answer == e.answer })
    }

    /** Pins or unpins [e]: pinned sums sit at the top and stay when history is cleared or runs past [MAX]. */
    fun pin(c: Context, e: Entry, on: Boolean) =
        save(c, all(c).map { if (it.sum == e.sum && it.at == e.at) Entry(it.sum, it.keys, it.answer, it.at, on) else it })

    /** Deletes [e]: it goes to the recycle bin first (kept 30 days, and can be put back). */
    fun delete(c: Context, e: Entry) {
        val gone = all(c).filter { it.sum == e.sum && it.at == e.at }
        if (gone.isEmpty()) return
        PlentyBin.put(c, BIN_SUM, line(e), c.getString(R.string.calc_bin_sum), toJson(gone).toString())
        save(c, all(c).filterNot { it.sum == e.sum && it.at == e.at })
    }

    /**
     * Clears history; pinned sums stay unless [pins] too. What's cleared goes to the recycle bin as one item, so it
     * can all be put back for 30 days.
     */
    fun clear(c: Context, pins: Boolean = false) {
        val all = all(c)
        val gone = if (pins) all else all.filterNot { it.pinned }
        if (gone.isEmpty()) return
        PlentyBin.put(c, BIN_HISTORY, c.resources.getQuantityString(R.plurals.calc_bin_history, gone.size, gone.size),
            c.getString(R.string.calc_bin_history_detail), toJson(gone).toString())
        save(c, if (pins) emptyList() else all.filter { it.pinned })
    }

    /** "12 × 3 = 36", in the region's marks, for the recycle bin. */
    private fun line(e: Entry) = CalcFormat.shown(e.sum + " = " + Calc.format(e.answer, null, true))

    /** Bin kinds: one sum, a cleared history, cleared saved conversions. */
    const val BIN_SUM = "calc_sum"
    const val BIN_HISTORY = "calc_history"
    const val BIN_SAVED = "calc_saved"

    /** Puts something from the recycle bin back (see [PlentyBin.restorers]). True if it worked. */
    fun restore(c: Context, e: PlentyBin.Entry): Boolean = try {
        when (e.kind) {
            BIN_SUM, BIN_HISTORY -> {
                val a = JSONArray(e.data)
                val back = (0 until minOf(a.length(), MAX * 2)).mapNotNull { i -> a.optJSONObject(i)?.let(::entry) }
                if (back.isEmpty()) false else {
                    val have = all(c)
                    save(c, have + back.filter { n -> have.none { it.sum == n.sum && it.at == n.at } })
                    true
                }
            }
            BIN_SAVED -> {
                val a = JSONArray(e.data)
                val prefs = CalcPrefs(c)
                val back = (0 until minOf(a.length(), 100)).mapNotNull { a.optString(it, "").takeIf(CalcData::isConversion) }
                prefs.saved = (prefs.saved + back.filterNot { it in prefs.saved }).take(ConverterScreen.MAX_SAVED)
                true
            }
            else -> false
        }
    } catch (_: Exception) {
        false
    }

    /** Pinned first, then newest first. */
    fun shown(list: List<Entry>) = list.filter { it.pinned } + list.filterNot { it.pinned }

    /** Saves [list], keeping every pinned sum and the newest [MAX] others. */
    fun save(c: Context, list: List<Entry>) {
        val kept = list.filter { it.pinned }.take(MAX) + list.filterNot { it.pinned }.take(MAX)
        prefs(c).edit().putString("list", toJson(kept.sortedByDescending { it.at }).toString()).apply()
    }

    fun toJson(list: List<Entry>) = JSONArray(list.map { e ->
        JSONObject().put("sum", e.sum).put("keys", JSONArray(e.keys)).put("answer", e.answer).put("at", e.at).also { if (e.pinned) it.put("pinned", true) }
    })
}

/**
 * Your data: history (with pins), the memory number, and saved and recent conversions, as one .json file. Bringing
 * one in adds the sums and conversions you don't have; its memory number is used only if yours is empty.
 */
object CalcData : PlentyDataSource {
    override val appName = "Plenty Calculator"
    override val kind = "history"

    private const val MAX_IMPORT = 5 * 1024 * 1024

    /** The line on Your data's export card: "42 sums, 3 saved conversions". */
    override fun partLine(context: Context, part: String): String {
        val sums = CalcHistory.all(context).size
        val saved = CalcPrefs(context).saved.size
        val r = context.resources
        return r.getQuantityString(R.plurals.calc_data_sums, sums, sums) + ", " + r.getQuantityString(R.plurals.calc_bin_saved, saved, saved)
    }

    override fun export(context: Context) = PlentyExport(
        "plenty-calculator-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        JSONObject().put("app", "calculator").put("history", CalcHistory.toJson(CalcHistory.all(context))).also { o ->
            val prefs = CalcPrefs(context)
            if (prefs.hasMemory) o.put("memory", prefs.memory)
            o.put("saved", JSONArray(prefs.saved))
            o.put("recent", JSONArray(prefs.recent))
        }.toString(2).toByteArray(),
    )

    /** A conversion as stored ("length|cm|in"): short, and only letters, digits and _ between the bars. */
    private val CONVERSION = Regex("^[a-z]{1,12}\\|[A-Za-z0-9_]{1,12}\\|[A-Za-z0-9_]{1,12}$")

    fun isConversion(s: String) = CONVERSION.matches(s)

    private fun conversions(a: JSONArray?): List<String> =
        if (a == null) emptyList() else (0 until minOf(a.length(), 100)).mapNotNull { a.optString(it, "").takeIf(CONVERSION::matches) }

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        // 200 sums are a few tens of KB: anything this big isn't a calculator history
        if (bytes.size > MAX_IMPORT) throw IllegalArgumentException(context.getString(R.string.calc_import_too_big))
        val o = try {
            JSONObject(bytes.toString(Charsets.UTF_8))
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        }
        val a = o.optJSONArray("history") ?: throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        val prefs = CalcPrefs(context)
        val saved = conversions(o.optJSONArray("saved")).filterNot { it in prefs.saved }
        prefs.saved = (prefs.saved + saved).take(ConverterScreen.MAX_SAVED)
        prefs.recent = (prefs.recent + conversions(o.optJSONArray("recent"))).distinct().take(ConverterScreen.MAX_RECENT)
        val memory = o.optDouble("memory", Double.NaN)
        val tookMemory = !prefs.hasMemory && !memory.isNaN() && !memory.isInfinite()
        if (tookMemory) prefs.memory = memory
        val have = CalcHistory.all(context)
        // only the newest MAX are kept anyway, so a huge file isn't read through to the end
        val add = (0 until minOf(a.length(), CalcHistory.MAX * 5)).mapNotNull { i -> a.optJSONObject(i)?.let(CalcHistory::entry) }
            .distinctBy { it.sum to it.at }
            .filter { n -> have.none { it.sum == n.sum && it.at == n.at } }
        if (add.isEmpty()) {
            return context.getString(if (saved.isEmpty() && !tookMemory) R.string.calc_import_nothing else R.string.calc_import_extras)
        }
        CalcHistory.save(context, have + add)
        // what was actually added (an old sum past the newest 200 isn't kept)
        val after = CalcHistory.all(context)
        val n = add.count { e -> after.any { it.sum == e.sum && it.at == e.at } }
        return context.resources.getQuantityString(R.plurals.calc_imported, n, n)
    }
}
