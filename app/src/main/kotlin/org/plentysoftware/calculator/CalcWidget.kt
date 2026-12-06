package org.plentysoftware.calculator

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.os.Build
import android.widget.RemoteViews
import org.json.JSONArray
import org.plentysoftware.theme.PlentyTheme

/**
 * A working calculator on the home screen: the basic keys and the display. Every widget shares one sum, kept on
 * the phone; = adds it to History like the app does. Tap the display to open the app.
 */
class CalcWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = draw(context)

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == ACTION_KEY) {
            val key = intent.getStringExtra(EXTRA_KEY) ?: return
            if (key !in KEYS.map { it.second }) return
            val sum = load(context)
            val worked = sum.press(key)
            if (worked) CalcHistory.add(context, CalcHistory.Entry(sum.done, ArrayList(Calc.keysFor(sum.answer)), sum.answer, System.currentTimeMillis()))
            save(context, sum)
            draw(context)
            return
        }
        super.onReceive(context, intent)
    }

    companion object {
        private const val ACTION_KEY = "org.plentysoftware.calculator.WIDGET_KEY"
        private const val EXTRA_KEY = "key"

        /** Each key's view and what it presses. */
        private val KEYS = listOf(
            R.id.calc_w_0 to "0", R.id.calc_w_1 to "1", R.id.calc_w_2 to "2", R.id.calc_w_3 to "3", R.id.calc_w_4 to "4",
            R.id.calc_w_5 to "5", R.id.calc_w_6 to "6", R.id.calc_w_7 to "7", R.id.calc_w_8 to "8", R.id.calc_w_9 to "9",
            R.id.calc_w_pt to ".", R.id.calc_w_add to Calc.ADD, R.id.calc_w_sub to Calc.SUB, R.id.calc_w_mul to Calc.MUL,
            R.id.calc_w_div to Calc.DIV, R.id.calc_w_pct to Calc.PCT, R.id.calc_w_br to "( )", R.id.calc_w_del to "del",
            R.id.calc_w_ac to "ac", R.id.calc_w_eq to "=",
        )

        private fun prefs(c: Context) = c.getSharedPreferences("plenty_calculator_widget", Context.MODE_PRIVATE)

        private fun load(c: Context): WidgetSum {
            val p = prefs(c)
            val keys = try {
                JSONArray(p.getString("keys", "[]")).let { a -> (0 until minOf(a.length(), Calc.MAX_KEYS)).map { a.getString(it) }.toMutableList() }
            } catch (_: Exception) {
                ArrayList()
            }
            return WidgetSum(keys, java.lang.Double.longBitsToDouble(p.getLong("answer", 0)), p.getBoolean("shown", false), p.getString("done", "")!!)
        }

        private fun save(c: Context, w: WidgetSum) {
            prefs(c).edit()
                .putString("keys", JSONArray(w.keys).toString())
                .putLong("answer", java.lang.Double.doubleToRawLongBits(w.answer))
                .putBoolean("shown", w.shown)
                .putString("done", w.done)
                .putString("problem", w.problem?.name)
                .apply()
        }

        /** Redraws every Plenty Calculator widget. */
        fun draw(c: Context) {
            val manager = AppWidgetManager.getInstance(c)
            val ids = manager.getAppWidgetIds(ComponentName(c, CalcWidget::class.java))
            if (ids.isEmpty()) return
            val sum = load(c)
            val group = CalcPrefs(c).grouping
            val problem = prefs(c).getString("problem", null)?.let { name -> Calc.Why.entries.firstOrNull { it.name == name } }
            val v = RemoteViews(c.packageName, R.layout.calc_widget)
            // in the region's marks (Settings, Format): 1.284,5 in Germany
            CalcFormat.load(c)
            v.setTextViewText(R.id.calc_w_sum, CalcFormat.shown(if (problem != null) Calc.show(sum.keys, group) else sum.top(group)))
            v.setTextViewText(R.id.calc_w_answer, problem?.let { c.getString(why(it)) } ?: CalcFormat.shown(sum.main(group)))
            v.setTextViewText(R.id.calc_w_pt, CalcFormat.decimal.toString())
            v.setContentDescription(R.id.calc_w_pt, c.getString(if (CalcFormat.decimal == ',') R.string.calc_comma else R.string.calc_point))
            KEYS.forEachIndexed { i, (id, key) ->
                val i2 = Intent(c, CalcWidget::class.java).setAction(ACTION_KEY).putExtra(EXTRA_KEY, key)
                v.setOnClickPendingIntent(id, PendingIntent.getBroadcast(c, 100 + i, i2, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
            }
            v.setOnClickPendingIntent(R.id.calc_w_display, PendingIntent.getActivity(c, 1, CalcShortcuts.open(c, null), PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
            // = in the accent colour from Make it yours, where Android lets a widget be tinted
            if (Build.VERSION.SDK_INT >= 31) {
                try {
                    val accent = PlentyTheme.buttonColor(c)
                    v.setColorStateList(R.id.calc_w_eq, "setBackgroundTintList", ColorStateList.valueOf(accent))
                    v.setTextColor(R.id.calc_w_eq, PlentyTheme.onColor(accent))
                } catch (_: Exception) {
                }
            }
            manager.updateAppWidget(ids, v)
        }

        private fun why(w: Calc.Why) = when (w) {
            Calc.Why.DIVIDE_BY_ZERO -> R.string.calc_divide_by_zero
            Calc.Why.NOT_A_NUMBER -> R.string.calc_not_a_number
            Calc.Why.TOO_BIG -> R.string.calc_too_big
            Calc.Why.INCOMPLETE -> R.string.calc_incomplete
        }
    }
}
