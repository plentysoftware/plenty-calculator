package org.plentysoftware.calculator

import android.content.Context
import org.plentysoftware.theme.PlentyRegion
import java.text.DecimalFormatSymbols
import java.util.Locale

/**
 * How numbers are written on screen: the decimal mark and the thousands mark of the region (Settings, Language and
 * region; Format follows it). Australia writes 1,284.5; Germany 1.284,5; France 1 284,5; Switzerland 1’284.5.
 *
 * Inside, the calculator always works with "." for the point and "," for thousands (Calc.format, the keys, history):
 * [shown] turns that into the region's marks at the last moment, and [toPlain] turns typed or pasted text back.
 * Until [load] runs (and in the unit tests) it's 1,284.5.
 */
object CalcFormat {
    @Volatile
    var decimal = '.'
        private set

    @Volatile
    var group = ','
        private set

    /** Thousands marks a region can use. Anything else is written as ",". */
    private val GROUPS = setOf(',', '.', ' ', ' ', ' ', '\'', '’')

    /**
     * Reads the region's marks (PlentyRegion, the same as every Plenty app's Format). Call when the app starts and
     * whenever a screen comes back (the region may have changed).
     */
    fun load(c: Context) {
        val (d, g) = try {
            clean(PlentyRegion.decimalSeparator(c), PlentyRegion.thousandsSeparator(c))
        } catch (_: Exception) {
            '.' to ','
        }
        set(d, g)
    }

    /** The decimal and thousands marks for [locale], kept to ones that read clearly. */
    fun marks(locale: Locale): Pair<Char, Char> {
        val s = DecimalFormatSymbols.getInstance(locale)
        return clean(s.decimalSeparator, s.groupingSeparator)
    }

    /** A region's marks kept to ones that read clearly: "." or "," for the point, a thousands mark that differs. */
    fun clean(decimal: Char, thousands: Char): Pair<Char, Char> {
        val d = decimal.takeIf { it == '.' || it == ',' } ?: '.'
        var g = thousands.takeIf { it in GROUPS } ?: ','
        if (g == d) g = if (d == ',') '.' else ','
        return d to g
    }

    /** For tests and [load]. */
    fun set(decimal: Char, group: Char) {
        this.decimal = if (decimal == ',') ',' else '.'
        this.group = if (group in GROUPS && group != this.decimal) group else if (this.decimal == ',') '.' else ','
    }

    /** "1,284.5" (as the calculator writes it inside) in the region's marks: "1.284,5" in Germany. */
    fun shown(s: String): String {
        val d = decimal
        val g = group
        if (d == '.' && g == ',') return s
        val out = StringBuilder(s.length)
        for (c in s) out.append(
            when (c) {
                ',' -> g
                '.' -> d
                else -> c
            }
        )
        return out.toString()
    }

    /**
     * Typed or pasted text in the region's marks back to how the calculator reads it ("." for the point, thousands
     * marks left out). Where the region writes a decimal comma, a "." is still taken as the point (many keyboards
     * only have a "."), unless it's plainly a thousands mark: 1 to 3 digits (not starting with 0) before it and
     * exactly 3 after, as in 1.284 or 12.500.000.
     */
    fun toPlain(s: String): String {
        val d = decimal
        val g = group
        if (d == '.') {
            // thousands spaces or apostrophes (Switzerland) go; commas are left for Calc.fromText, which knows them
            return if (g == ',') s else s.filterIndexed { i, c -> !(c == g && between(s, i)) }
        }
        val out = StringBuilder(s.length)
        var i = 0
        while (i < s.length) {
            val c = s[i]
            when {
                c == ',' -> out.append('.')
                c == '.' && thousandsDot(s, i) -> {}
                c != '.' && c == g && between(s, i) -> {}
                else -> out.append(c)
            }
            i++
        }
        return out.toString()
    }

    private fun between(s: String, i: Int) = s.getOrNull(i - 1)?.isDigit() == true && s.getOrNull(i + 1)?.isDigit() == true

    private fun thousandsDot(s: String, i: Int): Boolean {
        val after = s.drop(i + 1).takeWhile { it.isDigit() }
        if (after.length != 3) return false
        val before = s.take(i).takeLastWhile { it.isDigit() }
        if (before.isEmpty()) return false
        // 12.500.000: the dot before this one was a thousands mark too
        val earlier = s.getOrNull(i - before.length - 1)
        if (earlier == '.' && before.length == 3) return true
        return before.length in 1..3 && before[0] != '0'
    }
}
