package org.plentysoftware.calculator

import android.content.Context
import org.plentysoftware.share.PlentyDataSource
import org.plentysoftware.share.PlentyExport
import org.json.JSONArray
import org.json.JSONObject
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Plenty Calculator's own settings. */
class CalcPrefs(context: Context) {
    private val p = context.getSharedPreferences("plenty_calculator", Context.MODE_PRIVATE)

    var degrees: Boolean
        get() = p.getBoolean("degrees", true)
        set(v) = p.edit().putBoolean("degrees", v).apply()

    /** Decimal places to show: -1 is as many as it needs. */
    var places: Int
        get() = p.getInt("places", -1)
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

    /** The scientific keys open in portrait (sideways they always show). */
    var scientific: Boolean
        get() = p.getBoolean("scientific", false)
        set(v) = p.edit().putBoolean("scientific", v).apply()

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

    class Entry(val sum: String, val keys: List<String>, val answer: Double, val at: Long)

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_calculator_history", Context.MODE_PRIVATE)

    fun all(c: Context): List<Entry> = try {
        val a = JSONArray(prefs(c).getString("list", "[]"))
        (0 until a.length()).map { i ->
            val o = a.getJSONObject(i)
            val k = o.optJSONArray("keys")
            Entry(o.getString("sum"), if (k == null) emptyList() else (0 until k.length()).map { k.getString(it) }, o.getDouble("answer"), o.optLong("at"))
        }
    } catch (_: Exception) {
        emptyList()
    }

    fun add(c: Context, e: Entry) {
        if (!CalcPrefs(c).keepHistory) return
        val list = listOf(e) + all(c).filterNot { it.sum == e.sum && it.answer == e.answer }
        save(c, list.take(MAX))
    }

    fun clear(c: Context) = save(c, emptyList())

    fun save(c: Context, list: List<Entry>) {
        prefs(c).edit().putString("list", toJson(list).toString()).apply()
    }

    fun toJson(list: List<Entry>) = JSONArray(list.map { e ->
        JSONObject().put("sum", e.sum).put("keys", JSONArray(e.keys)).put("answer", e.answer).put("at", e.at)
    })
}

/** Move your data: your history as one .json file. Bringing one in adds the sums you don't have. */
object CalcData : PlentyDataSource {
    override val appName = "Plenty Calculator"
    override val kind = "history"

    override fun export(context: Context) = PlentyExport(
        "plenty-calculator-" + SimpleDateFormat("yyyy-MM-dd-HHmm", Locale.US).format(Date()) + ".json",
        "application/json",
        JSONObject().put("app", "calculator").put("history", CalcHistory.toJson(CalcHistory.all(context))).toString(2).toByteArray(),
    )

    override fun import(context: Context, bytes: ByteArray, name: String?): String {
        val o = try {
            JSONObject(bytes.toString(Charsets.UTF_8))
        } catch (_: Exception) {
            throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        }
        val a = o.optJSONArray("history") ?: throw IllegalArgumentException(context.getString(R.string.calc_not_history))
        val have = CalcHistory.all(context)
        val add = (0 until a.length()).mapNotNull { i ->
            val e = a.optJSONObject(i) ?: return@mapNotNull null
            val k = e.optJSONArray("keys")
            CalcHistory.Entry(e.optString("sum"), if (k == null) emptyList() else (0 until k.length()).map { k.getString(it) }, e.optDouble("answer"), e.optLong("at"))
        }.filter { n -> have.none { it.sum == n.sum && it.at == n.at } }
        CalcHistory.save(context, (have + add).sortedByDescending { it.at }.take(CalcHistory.MAX))
        return context.getString(R.string.calc_imported, add.size)
    }
}
