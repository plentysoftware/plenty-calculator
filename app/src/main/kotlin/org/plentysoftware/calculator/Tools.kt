package org.plentysoftware.calculator

import java.time.DayOfWeek
import java.time.LocalDate
import java.time.Period
import java.time.temporal.ChronoUnit
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.floor
import kotlin.math.pow
import kotlin.math.round

/** The sums behind the tools. Plain Kotlin, so the unit tests check every one. */
object Tools {

    // ---------------------------------------------------------------- GST

    class Gst(val excluding: Double, val gst: Double, val including: Double)

    /** [amount] with GST at [rate] percent: [includes] means the amount already has GST in it (find the GST in it). */
    fun gst(amount: Double, rate: Double, includes: Boolean): Gst {
        val r = rate / 100
        return if (includes) {
            val ex = amount / (1 + r)
            Gst(Calc.tidy(ex), Calc.plus(amount, -ex), amount)
        } else {
            val g = amount * r
            Gst(amount, Calc.tidy(g), Calc.plus(amount, g))
        }
    }

    // ---------------------------------------------------------------- percent and discount

    /** [p] percent of [of]: 15% of 80 is 12. */
    fun percentOf(p: Double, of: Double) = Calc.tidy(of * p / 100)

    /** [part] as a percentage of [whole]: 12 is 15% of 80. NaN when [whole] is 0. */
    fun whatPercent(part: Double, whole: Double) = if (whole == 0.0) Double.NaN else Calc.tidy(part / whole * 100)

    /** The percentage change from [from] to [to]: 80 to 100 is a 25% rise. NaN from 0. */
    fun change(from: Double, to: Double) = if (from == 0.0) Double.NaN else Calc.tidy((to - from) / abs(from) * 100)

    class Discount(val pay: Double, val save: Double)

    /** [price] with [percentOff] taken off. */
    fun discount(price: Double, percentOff: Double): Discount {
        val save = Calc.tidy(price * percentOff / 100)
        return Discount(Calc.plus(price, -save), save)
    }

    // ---------------------------------------------------------------- tip and split

    class Split(val tip: Double, val total: Double, val each: Double)

    /**
     * [bill] plus a [tipPercent] tip, shared by [people]. [roundUp]: each person's share goes up to the next whole
     * dollar (the tip grows to match).
     */
    fun split(bill: Double, tipPercent: Double, people: Int, roundUp: Boolean): Split {
        val n = people.coerceAtLeast(1)
        val tip = bill * tipPercent / 100
        val total = bill + tip
        if (!roundUp) return Split(Calc.tidy(tip), Calc.tidy(total), Calc.tidy(total / n))
        // 33.3333 rounds to 34; 34.00000000001 (noise) stays 34
        val each = ceil(Calc.tidy(total / n) - 1e-9)
        val newTotal = each * n
        return Split(Calc.plus(newTotal, -bill), newTotal, each)
    }

    // ---------------------------------------------------------------- dates

    class Between(val days: Long, val weeks: Long, val weekDays: Long, val period: Period, val workingDays: Long)

    /**
     * From [a] to [b] (either order). [includeEnd]: count the last day too (Monday to Friday is 5 days, not 4).
     * Working days are Monday to Friday; public holidays aren't known, so they aren't taken off.
     */
    fun between(a: LocalDate, b: LocalDate, includeEnd: Boolean): Between {
        val start = if (a <= b) a else b
        val end0 = if (a <= b) b else a
        val end = if (includeEnd) end0.plusDays(1) else end0
        val days = ChronoUnit.DAYS.between(start, end)
        var working = (days / 7) * 5
        var d = start.plusDays((days / 7) * 7)
        while (d < end) {
            if (d.dayOfWeek != DayOfWeek.SATURDAY && d.dayOfWeek != DayOfWeek.SUNDAY) working++
            d = d.plusDays(1)
        }
        return Between(days, days / 7, days % 7, Period.between(start, end), working)
    }

    /** [date] moved by the given amounts: forward, or back when [back]. */
    fun add(date: LocalDate, years: Int, months: Int, weeks: Int, days: Int, back: Boolean): LocalDate {
        val s = if (back) -1L else 1L
        return date.plusYears(s * years).plusMonths(s * months).plusWeeks(s * weeks).plusDays(s * days)
    }

    // ---------------------------------------------------------------- loans and savings

    class Loan(val repayment: Double, val count: Int, val total: Double, val interest: Double)

    /**
     * A loan of [amount] at [ratePercent] a year over [years], paid [perYear] times a year (12 monthly, 26 fortnightly,
     * 52 weekly). The usual amortising loan: the same repayment every time, interest on what's left.
     */
    fun loan(amount: Double, ratePercent: Double, years: Double, perYear: Int): Loan? {
        val n = round(years * perYear).toInt()
        if (amount <= 0 || n <= 0 || ratePercent < 0) return null
        val r = ratePercent / 100 / perYear
        val pay = if (r == 0.0) amount / n else amount * r / (1 - (1 + r).pow(-n))
        val total = pay * n
        return Loan(Calc.tidy(pay), n, Calc.tidy(total), Calc.plus(total, -amount))
    }

    class Savings(val balance: Double, val deposited: Double, val interest: Double)

    /**
     * [start] plus [deposit] put in [perYear] times a year, for [years], earning [ratePercent] a year, added on each
     * time a deposit goes in (deposits at the end of each period).
     */
    fun savings(start: Double, deposit: Double, ratePercent: Double, years: Double, perYear: Int): Savings? {
        val n = round(years * perYear).toInt()
        if (n < 0 || ratePercent < 0 || perYear <= 0) return null
        val r = ratePercent / 100 / perYear
        val growth = (1 + r).pow(n)
        val balance = start * growth + if (r == 0.0) deposit * n else deposit * (growth - 1) / r
        val deposited = start + deposit * n
        return Savings(Calc.tidy(balance), Calc.tidy(deposited), Calc.plus(balance, -deposited))
    }

    // ---------------------------------------------------------------- unit price

    enum class Measure(val label: String, val toBase: Double, val kind: Int) {
        G("g", 1.0, 0), KG("kg", 1000.0, 0), ML("mL", 1.0, 1), L("L", 1000.0, 1), EACH("each", 1.0, 2)
    }

    /** The price per gram, per millilitre or each. Null without a price or a size. */
    fun perBase(price: Double, size: Double, measure: Measure): Double? =
        if (price < 0 || size <= 0) null else price / (size * measure.toBase)

    /** How a price per base unit reads: per 100 g, per 1 kg, per 100 mL, per 1 L, or each. */
    fun perShown(perBase: Double, measure: Measure, big: Boolean): Double = when (measure.kind) {
        2 -> perBase
        else -> perBase * if (big) 1000 else 100
    }

    /** Which of [items] (price per base, and kind) is cheapest: only items measured the same way are compared. */
    fun cheapest(items: List<Pair<Double?, Int>>): Int? {
        val kinds = items.filter { it.first != null }.map { it.second }.distinct()
        if (kinds.size != 1) return null
        val priced = items.withIndex().filter { it.value.first != null }
        if (priced.size < 2) return null
        return priced.minByOrNull { it.value.first!! }!!.index
    }

    // ---------------------------------------------------------------- fuel

    class Trip(val fuel: Double, val cost: Double, val each: Double)

    /**
     * Metric: [distance] km at [use] L/100 km, [price] dollars a litre. Imperial: miles, mpg and dollars a gallon.
     * [both]: there and back. Shared by [people].
     */
    fun trip(distance: Double, use: Double, price: Double, both: Boolean, people: Int, metric: Boolean): Trip? {
        if (distance < 0 || use <= 0 || price < 0) return null
        val d = distance * if (both) 2 else 1
        val fuel = if (metric) d * use / 100 else d / use
        val cost = fuel * price
        return Trip(Calc.tidy(fuel), Calc.tidy(cost), Calc.tidy(cost / people.coerceAtLeast(1)))
    }

    // ---------------------------------------------------------------- number bases

    /** [text] as a whole number in [base] (2, 8, 10 or 16), or null. Spaces are allowed; up to 63 bits, or a minus. */
    fun parseBase(text: String, base: Int): Long? {
        val t = text.replace(" ", "").replace("_", "").let { if (base == 16) it.removePrefix("0x").removePrefix("0X") else it }
        if (t.isEmpty() || t == "-") return null
        return t.toLongOrNull(base)
    }

    /** [v] in [base]: binary in groups of 4, hex in capitals. */
    fun showBase(v: Long, base: Int): String {
        val neg = v < 0
        val digits = abs(v).toString(base).uppercase()
        val grouped = when (base) {
            2 -> digits.reversed().chunked(4).joinToString(" ").reversed()
            16 -> digits.reversed().chunked(4).joinToString(" ").reversed()
            10 -> digits.reversed().chunked(3).joinToString(",").reversed()
            else -> digits
        }
        return (if (neg) "-" else "") + grouped
    }

    // ---------------------------------------------------------------- money

    /** Money to the cent, rounded the way people do (0.125 is 0.13). */
    fun cents(v: Double) = java.math.BigDecimal.valueOf(v).setScale(2, java.math.RoundingMode.HALF_UP).toDouble()
}

/** Answers as fractions: 0.75 is 3/4, 1.5 is 1 1/2 (or 3/2). */
object Fractions {
    class F(val whole: Long, val num: Long, val den: Long, val negative: Boolean)

    /** The fraction [v] is, with a bottom number up to [maxDen], or null if it isn't one (π, 0.1234567). */
    fun of(v: Double, maxDen: Long = 10000): F? {
        if (v.isNaN() || v.isInfinite() || abs(v) >= 1e12) return null
        val a = abs(v)
        val w = floor(a)
        val frac = a - w
        if (frac < 1e-12) return null
        // continued fractions: the best fraction for each size of bottom number
        var h0 = 0L; var h1 = 1L; var k0 = 1L; var k1 = 0L
        var x = frac
        repeat(40) {
            val ai = floor(x).toLong()
            val h2 = ai * h1 + h0
            val k2 = ai * k1 + k0
            if (k2 > maxDen) return null
            h0 = h1; h1 = h2; k0 = k1; k1 = k2
            if (abs(frac - h1.toDouble() / k1) <= 1e-12 * maxOf(1.0, a)) {
                return F(w.toLong(), h1, k1, v < 0)
            }
            val rest = x - ai
            if (rest < 1e-15) return null
            x = 1 / rest
        }
        return null
    }

    /** "1 1/2" (mixed) or "3/2", with a − for a minus. */
    fun show(f: F, mixed: Boolean, group: Boolean): String {
        val sign = if (f.negative) "−" else ""
        fun n(x: Long) = Calc.format(x.toDouble(), 0, group)
        return if (mixed || f.whole == 0L) {
            if (f.whole == 0L) "$sign${f.num}/${f.den}" else "$sign${n(f.whole)} ${f.num}/${f.den}"
        } else "$sign${n(f.whole * f.den + f.num)}/${f.den}"
    }
}

/**
 * Currency rates from Frankfurter (https://frankfurter.dev): one euro in every other currency. Only parsing here;
 * fetching and keeping them is [CalcRates].
 */
object Rates {
    const val URL = "https://api.frankfurter.dev/v2/rates?base=EUR"

    class Parsed(val rates: Map<String, Double>, val date: String)

    private val CODE = Regex("^[A-Z]{3}$")

    /** Gold, silver and the like come as currencies too; they aren't money you'd convert to. */
    private val NOT_MONEY = setOf("XAU", "XAG", "XPT", "XPD", "XDR", "BTC", "ETH", "SOL", "XRP", "USDT", "USDC")

    /**
     * The answer from [URL]: a list of {"date", "base", "quote", "rate"}. Anything odd in it (a bad code, a rate that
     * isn't above 0, another base) is skipped; null if nothing usable is left.
     */
    fun parse(json: String): Parsed? {
        if (json.length > 2_000_000) return null
        val rates = HashMap<String, Double>()
        var date = ""
        val objects = Regex("\\{[^{}]*\\}").findAll(json)
        for (m in objects) {
            val o = m.value
            fun str(k: String) = Regex("\"$k\"\\s*:\\s*\"([^\"]*)\"").find(o)?.groupValues?.get(1)
            val base = str("base")?.uppercase() ?: continue
            val quote = str("quote")?.uppercase() ?: continue
            val rate = Regex("\"rate\"\\s*:\\s*([0-9.eE+-]+)").find(o)?.groupValues?.get(1)?.toDoubleOrNull() ?: continue
            if (base != "EUR" || !CODE.matches(quote) || quote in NOT_MONEY || rate <= 0 || rate.isInfinite() || rate.isNaN()) continue
            rates[quote] = rate
            str("date")?.takeIf { Regex("^\\d{4}-\\d{2}-\\d{2}$").matches(it) && it > date }?.let { date = it }
        }
        rates["EUR"] = 1.0
        return if (rates.size < 2) null else Parsed(rates, date)
    }
}
