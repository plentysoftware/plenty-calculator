package org.plentysoftware.calculator

import android.app.DatePickerDialog
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.ViewCompat
import org.fossify.commons.extensions.getDatePickerDialogTheme
import org.plentysoftware.theme.PlentyRegion
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.format.FormatStyle
import java.time.format.TextStyle
import java.util.Locale

/**
 * The tools: GST, percent and discount, tip and split, date maths, loans and savings, unit price, trip fuel cost
 * and number bases. Each is a page of boxes with the answers underneath, worked out as you type. What's typed is
 * kept, so a tool opens as you left it. Tap any answer to copy it.
 */
class ToolScreens(private val a: MainActivity, private val ui: CalcUi) {
    private val prefs = ui.prefs
    private fun dp(v: Int) = ui.dp(v)
    // with nothing to fill in, plain getString: "Tip (%)" isn't a format to fill
    private fun s(id: Int, vararg args: Any): String = if (args.isEmpty()) a.getString(id) else a.getString(id, *args)

    fun view(mode: Mode): View {
        val col = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, 0, 0, dp(24))
        }
        when (mode) {
            Mode.GST -> gst(col)
            Mode.PERCENT -> percent(col)
            Mode.SPLIT -> split(col)
            Mode.DATES -> dates(col)
            Mode.LOAN -> loan(col)
            Mode.UNIT_PRICE -> unitPrice(col)
            Mode.FUEL -> fuel(col)
            Mode.BASES -> bases(col)
            else -> {}
        }
        col.addView(ui.words(s(R.string.calc_tool_tip), 13f, ui.muted).apply { gravity = Gravity.CENTER; setPadding(dp(8), dp(16), dp(8), 0) }, ui.full())
        return ScrollView(a).apply {
            isFillViewport = true
            clipToPadding = false
            addView(col)
        }
    }

    private fun num(f: EditText) = CalcUi.number(f.text.toString())

    /** A number with no more than 10 places (or the places setting), commas as set. */
    private fun n(v: Double?) = if (v == null || v.isNaN() || v.isInfinite()) "—" else CalcFormat.shown(Calc.format(v, prefs.placesOrNull, prefs.grouping))

    private fun pct(v: Double?) = if (v == null || v.isNaN() || v.isInfinite()) "—" else CalcFormat.shown(Calc.format(v, prefs.placesOrNull ?: 2, prefs.grouping).let { if (it.contains('.')) it.trimEnd('0').trimEnd('.') else it }) + "%"

    private fun money(v: Double?) = if (v == null) "—" else ui.money(v)

    /** Pills whose choice is kept under [key]. */
    private fun choice(box: LinearLayout, key: String, options: List<Pair<String, String>>, default: String, onPick: () -> Unit): () -> String {
        val now = prefs.field(key, default).takeIf { v -> options.any { it.first == v } } ?: default
        ui.pills(box, options, now) {
            prefs.setField(key, it)
            onPick()
        }
        return { prefs.field(key, default) }
    }

    /** − 2 + for a count (people). */
    private fun stepper(box: LinearLayout, label: String, key: String, min: Int, max: Int, default: Int, onChange: () -> Unit): () -> Int {
        fun get() = prefs.field(key, default.toString()).toIntOrNull()?.coerceIn(min, max) ?: default
        val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        row.addView(ui.words(label, 14f, ui.muted, bold = true), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val value = ui.words(get().toString(), 20f, ui.text, bold = true).apply { gravity = Gravity.CENTER; minWidth = dp(48) }
        fun set(v: Int) {
            prefs.setField(key, v.coerceIn(min, max).toString())
            value.text = get().toString()
            value.announceForAccessibility("$label ${get()}")
            onChange()
        }
        row.addView(ui.icon(org.fossify.commons.R.drawable.ic_minus_vector, s(R.string.calc_fewer, label), ui.opBg) { set(get() - 1) })
        row.addView(value)
        row.addView(ui.icon(org.fossify.commons.R.drawable.ic_plus_vector, s(R.string.calc_more, label), ui.opBg) { set(get() + 1) })
        box.addView(row, ui.full(12))
        return ::get
    }

    private fun card(col: LinearLayout, heading: String?): LinearLayout {
        if (heading != null) col.addView(ui.heading(heading))
        return ui.cardBox().also { col.addView(it, ui.full(if (heading == null) 4 else 0)) }
    }

    // ---------------------------------------------------------------- GST

    private fun gst(col: LinearLayout) {
        val rate = prefs.gstRate
        val rateText = pct(rate)
        val input = card(col, null)
        var calc: () -> Unit = {}
        val amount = ui.numberField(s(R.string.calc_amount), "gst_amount") { calc() }
        input.addView(ui.labelled(s(R.string.calc_amount), amount))
        val how = choice(input, "gst_how", listOf("add" to s(R.string.calc_gst_add, rateText), "out" to s(R.string.calc_gst_out)), "add") { calc() }
        (input.getChildAt(input.childCount - 1)).layoutParams = ui.full(12)
        val out = card(col, s(R.string.calc_results))
        val ex = ui.result(out, s(R.string.calc_gst_before))
        val g = ui.result(out, s(R.string.calc_gst_amount, rateText))
        ui.rule(out)
        val inc = ui.result(out, s(R.string.calc_gst_with), big = true)
        col.addView(ui.words(s(R.string.calc_gst_rate_note, rateText), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })
        calc = {
            val v = num(amount)
            val r = v?.let { Tools.gst(it, rate, how() == "out") }
            ex.text = money(r?.excluding)
            g.text = money(r?.gst)
            inc.text = money(r?.including)
        }
        calc()
    }

    // ---------------------------------------------------------------- percent and discount

    private fun percent(col: LinearLayout) {
        var calc: () -> Unit = {}
        val c1 = card(col, s(R.string.calc_pct_of_title))
        val p1 = ui.numberField(s(R.string.calc_percent_word), "pct_p1") { calc() }
        val y1 = ui.numberField(s(R.string.calc_of), "pct_y1") { calc() }
        c1.addView(ui.pair(ui.labelled(s(R.string.calc_percent_word), p1), ui.labelled(s(R.string.calc_of), y1)))
        val r1 = ui.result(c1, s(R.string.calc_answer), big = true)

        val c2 = card(col, s(R.string.calc_pct_what_title))
        val x2 = ui.numberField(s(R.string.calc_number), "pct_x2") { calc() }
        val y2 = ui.numberField(s(R.string.calc_of), "pct_y2") { calc() }
        c2.addView(ui.pair(ui.labelled(s(R.string.calc_number), x2), ui.labelled(s(R.string.calc_of), y2)))
        val r2 = ui.result(c2, s(R.string.calc_answer), big = true)

        val c3 = card(col, s(R.string.calc_pct_change_title))
        val a3 = ui.numberField(s(R.string.calc_from), "pct_a3") { calc() }
        val b3 = ui.numberField(s(R.string.calc_to), "pct_b3") { calc() }
        c3.addView(ui.pair(ui.labelled(s(R.string.calc_from), a3), ui.labelled(s(R.string.calc_to), b3)))
        val r3 = ui.result(c3, s(R.string.calc_change), big = true)

        val c4 = card(col, s(R.string.calc_discount_title))
        val price = ui.numberField(s(R.string.calc_price), "pct_price") { calc() }
        val off = ui.numberField(s(R.string.calc_percent_off), "pct_off") { calc() }
        c4.addView(ui.pair(ui.labelled(s(R.string.calc_price), price), ui.labelled(s(R.string.calc_percent_off), off)))
        val save = ui.result(c4, s(R.string.calc_you_save))
        val pay = ui.result(c4, s(R.string.calc_you_pay), big = true)
        calc = {
            r1.text = n(num(p1)?.let { p -> num(y1)?.let { Tools.percentOf(p, it) } })
            r2.text = pct(num(x2)?.let { x -> num(y2)?.let { Tools.whatPercent(x, it) } })
            r3.text = num(a3)?.let { f -> num(b3)?.let { t -> Tools.change(f, t) } }?.let { c ->
                if (c.isNaN()) "—" else when {
                    c > 0 -> s(R.string.calc_rise, pct(c))
                    c < 0 -> s(R.string.calc_fall, pct(-c))
                    else -> s(R.string.calc_no_change)
                }
            } ?: "—"
            val d = num(price)?.let { p -> num(off)?.let { Tools.discount(p, it) } }
            save.text = money(d?.save)
            pay.text = money(d?.pay)
        }
        calc()
    }

    // ---------------------------------------------------------------- tip and split

    private fun split(col: LinearLayout) {
        var calc: () -> Unit = {}
        val input = card(col, null)
        val bill = ui.numberField(s(R.string.calc_bill), "split_bill") { calc() }
        val tip = ui.numberField(s(R.string.calc_tip_percent), "split_tip", default = "10") { calc() }
        input.addView(ui.pair(ui.labelled(s(R.string.calc_bill), bill), ui.labelled(s(R.string.calc_tip_percent), tip)))
        // quick tips: fill the box
        val quick = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL }
        listOf("0", "10", "15", "20").forEach { t ->
            quick.addView(ui.words("$t%", 14f, ui.opText, bold = true).apply {
                gravity = Gravity.CENTER
                minHeight = dp(40)
                background = ui.ripple(ui.opBg, 18, stroke = ui.edge)
                setOnClickListener { tip.setText(t); tip.setSelection(t.length) }
                contentDescription = s(R.string.calc_tip_quick, t)
                ui.button(this)
            }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { if (quick.childCount > 0) marginStart = dp(8) })
        }
        input.addView(quick, ui.full(10))
        val people = stepper(input, s(R.string.calc_people), "split_people", 1, 99, 2) { calc() }
        val round = choice(input, "split_round", listOf("exact" to s(R.string.calc_exact), "up" to s(R.string.calc_round_up)), "exact") { calc() }
        (input.getChildAt(input.childCount - 1)).layoutParams = ui.full(12)
        val out = card(col, s(R.string.calc_results))
        val t = ui.result(out, s(R.string.calc_tip))
        val total = ui.result(out, s(R.string.calc_total))
        ui.rule(out)
        val each = ui.result(out, s(R.string.calc_each), big = true)
        calc = {
            val r = num(bill)?.let { b -> Tools.split(b, num(tip) ?: 0.0, people(), round() == "up") }
            t.text = money(r?.tip)
            total.text = money(r?.total)
            each.text = money(r?.each)
        }
        calc()
    }

    // ---------------------------------------------------------------- dates

    private fun date(key: String): LocalDate = try {
        LocalDate.parse(prefs.field(key, ""))
    } catch (_: Exception) {
        LocalDate.now()
    }

    /** A date as Settings, Format writes dates (05/12/2026 or 2026-12-05...). */
    private fun dateText(d: LocalDate): String = try {
        java.text.SimpleDateFormat(PlentyRegion.dateFormat(a), Locale.ENGLISH)
            .format(java.util.Date.from(d.atStartOfDay(java.time.ZoneId.systemDefault()).toInstant()))
    } catch (_: Exception) {
        d.format(DateTimeFormatter.ofLocalizedDate(FormatStyle.MEDIUM))
    }

    private fun dayName(d: LocalDate) = d.dayOfWeek.getDisplayName(TextStyle.FULL, Locale.ENGLISH)

    /** A button showing a date; tap to pick another. */
    private fun dateButton(box: LinearLayout, label: String, key: String, onChange: () -> Unit) {
        val btn = ui.words("", 18f, ui.text, bold = true).apply {
            gravity = Gravity.CENTER_VERTICAL
            minHeight = dp(52)
            setPadding(dp(14), 0, dp(14), 0)
            background = ui.ripple(PlentyTheme.mix(ui.card, ui.text, if (ui.dark) 0.08f else 0.05f), 16, stroke = ui.edge)
            setCompoundDrawablesRelativeWithIntrinsicBounds(R.drawable.calc_ic_date, 0, 0, 0)
            compoundDrawablePadding = dp(12)
            androidx.core.widget.TextViewCompat.setCompoundDrawableTintList(this, android.content.res.ColorStateList.valueOf(ui.textAccent))
        }
        fun show() {
            val d = date(key)
            btn.text = "${dayName(d).take(3)} ${dateText(d)}"
            btn.contentDescription = "$label: ${dayName(d)} ${dateText(d)}"
        }
        btn.setOnClickListener {
            val d = date(key)
            // Fossify's date picker colours (light, dark or black, with the app's accent), like the other Plenty apps
            DatePickerDialog(a, a.getDatePickerDialogTheme(), { _, y, m, day ->
                prefs.setField(key, LocalDate.of(y, m + 1, day).toString())
                show()
                onChange()
            }, d.year, d.monthValue - 1, d.dayOfMonth).apply {
                // weeks start on the day set in Settings, Format
                datePicker.firstDayOfWeek = PlentyRegion.firstDayOfWeek(a)
            }.show()
        }
        ui.button(btn)
        show()
        box.addView(ui.labelled(label, btn), ui.full(10))
    }

    private fun dates(col: LinearLayout) {
        val top = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        col.addView(top, ui.full())
        val body = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        col.addView(body, ui.full())
        fun draw(kind: String) {
            body.removeAllViews()
            if (kind == "between") between(body) else addDays(body)
        }
        val kind = choice(top, "date_kind", listOf("between" to s(R.string.calc_between), "add" to s(R.string.calc_add_take)), "between") { draw(prefs.field("date_kind", "between")) }
        draw(kind())
    }

    private fun between(col: LinearLayout) {
        var calc: () -> Unit = {}
        val input = card(col, null)
        dateButton(input, s(R.string.calc_from), "date_from") { calc() }
        dateButton(input, s(R.string.calc_to), "date_to") { calc() }
        val end = choice(input, "date_end", listOf("no" to s(R.string.calc_end_not_counted), "yes" to s(R.string.calc_end_counted)), "no") { calc() }
        (input.getChildAt(input.childCount - 1)).layoutParams = ui.full(12)
        val out = card(col, s(R.string.calc_results))
        val days = ui.result(out, s(R.string.calc_days), big = true)
        ui.rule(out)
        val weeks = ui.result(out, s(R.string.calc_weeks_days))
        val ymd = ui.result(out, s(R.string.calc_years_months_days))
        val work = ui.result(out, s(R.string.calc_working_days))
        col.addView(ui.words(s(R.string.calc_working_days_note), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })
        calc = {
            val b = Tools.between(date("date_from"), date("date_to"), end() == "yes")
            days.text = CalcFormat.shown(Calc.format(b.days.toDouble(), 0, prefs.grouping))
            weeks.text = s(R.string.calc_w_d, b.weeks, b.weekDays)
            ymd.text = s(R.string.calc_y_m_d, b.period.years, b.period.months, b.period.days)
            work.text = CalcFormat.shown(Calc.format(b.workingDays.toDouble(), 0, prefs.grouping))
        }
        calc()
    }

    private fun addDays(col: LinearLayout) {
        var calc: () -> Unit = {}
        val input = card(col, null)
        dateButton(input, s(R.string.calc_start_date), "date_start") { calc() }
        val back = choice(input, "date_dir", listOf("add" to s(R.string.calc_add), "take" to s(R.string.calc_take_away)), "add") { calc() }
        (input.getChildAt(input.childCount - 1)).layoutParams = ui.full(12)
        val y = ui.numberField(s(R.string.calc_years), "date_y", whole = true) { calc() }
        val m = ui.numberField(s(R.string.calc_months), "date_m", whole = true) { calc() }
        val w = ui.numberField(s(R.string.calc_weeks), "date_w", whole = true) { calc() }
        val d = ui.numberField(s(R.string.calc_days), "date_d", whole = true) { calc() }
        input.addView(ui.pair(ui.labelled(s(R.string.calc_years), y), ui.labelled(s(R.string.calc_months), m)), ui.full(12))
        input.addView(ui.pair(ui.labelled(s(R.string.calc_weeks), w), ui.labelled(s(R.string.calc_days), d)), ui.full(10))
        val out = card(col, s(R.string.calc_results))
        val result = ui.result(out, s(R.string.calc_date_result), big = true)
        val day = ui.result(out, s(R.string.calc_day_of_week))
        calc = {
            fun i(f: EditText) = num(f)?.toInt()?.coerceIn(0, 10000) ?: 0
            val r = try {
                Tools.add(date("date_start"), i(y), i(m), i(w), i(d), back() == "take")
            } catch (_: Exception) {
                null
            }
            result.text = r?.let { dateText(it) } ?: "—"
            day.text = r?.let { dayName(it) } ?: "—"
        }
        calc()
    }

    // ---------------------------------------------------------------- loans and savings

    private val frequencies get() = listOf("12" to s(R.string.calc_monthly), "26" to s(R.string.calc_fortnightly), "52" to s(R.string.calc_weekly))

    private fun loan(col: LinearLayout) {
        val top = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        col.addView(top, ui.full())
        val body = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        col.addView(body, ui.full())
        fun draw(kind: String) {
            body.removeAllViews()
            if (kind == "loan") loanBody(body) else savingsBody(body)
        }
        val kind = choice(top, "loan_kind", listOf("loan" to s(R.string.calc_loan), "save" to s(R.string.calc_savings)), "loan") { draw(prefs.field("loan_kind", "loan")) }
        draw(kind())
    }

    private fun loanBody(col: LinearLayout) {
        var calc: () -> Unit = {}
        val input = card(col, null)
        val amount = ui.numberField(s(R.string.calc_loan_amount), "loan_amount") { calc() }
        input.addView(ui.labelled(s(R.string.calc_loan_amount), amount))
        val rate = ui.numberField(s(R.string.calc_rate), "loan_rate") { calc() }
        val years = ui.numberField(s(R.string.calc_years), "loan_years", default = "30") { calc() }
        input.addView(ui.pair(ui.labelled(s(R.string.calc_rate), rate), ui.labelled(s(R.string.calc_years), years)), ui.full(12))
        input.addView(ui.words(s(R.string.calc_repayments), 14f, ui.muted, bold = true).apply { setPadding(dp(4), dp(14), 0, dp(6)) })
        val per = choice(input, "loan_per", frequencies, "12") { calc() }
        val out = card(col, s(R.string.calc_results))
        val pay = ui.result(out, s(R.string.calc_each_repayment), big = true)
        ui.rule(out)
        val count = ui.result(out, s(R.string.calc_repayment_count))
        val total = ui.result(out, s(R.string.calc_total_paid))
        val interest = ui.result(out, s(R.string.calc_total_interest))
        col.addView(ui.words(s(R.string.calc_loan_note), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })
        calc = {
            val r = num(amount)?.let { am -> num(rate)?.let { rt -> num(years)?.let { y -> Tools.loan(am, rt, y, per().toInt()) } } }
            pay.text = money(r?.repayment)
            count.text = r?.count?.toString() ?: "—"
            total.text = money(r?.total)
            interest.text = money(r?.interest)
        }
        calc()
    }

    private fun savingsBody(col: LinearLayout) {
        var calc: () -> Unit = {}
        val input = card(col, null)
        val start = ui.numberField(s(R.string.calc_start_amount), "save_start") { calc() }
        val deposit = ui.numberField(s(R.string.calc_deposit), "save_deposit") { calc() }
        input.addView(ui.pair(ui.labelled(s(R.string.calc_start_amount), start), ui.labelled(s(R.string.calc_deposit), deposit)))
        val rate = ui.numberField(s(R.string.calc_rate), "save_rate") { calc() }
        val years = ui.numberField(s(R.string.calc_years), "save_years", default = "5") { calc() }
        input.addView(ui.pair(ui.labelled(s(R.string.calc_rate), rate), ui.labelled(s(R.string.calc_years), years)), ui.full(12))
        input.addView(ui.words(s(R.string.calc_deposits), 14f, ui.muted, bold = true).apply { setPadding(dp(4), dp(14), 0, dp(6)) })
        val per = choice(input, "save_per", frequencies, "12") { calc() }
        val out = card(col, s(R.string.calc_results))
        val balance = ui.result(out, s(R.string.calc_balance), big = true)
        ui.rule(out)
        val deposited = ui.result(out, s(R.string.calc_put_in))
        val interest = ui.result(out, s(R.string.calc_interest_earned))
        col.addView(ui.words(s(R.string.calc_savings_note), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })
        calc = {
            val r = num(rate)?.let { rt -> num(years)?.let { y -> Tools.savings(num(start) ?: 0.0, num(deposit) ?: 0.0, rt, y, per().toInt()) } }
            balance.text = money(r?.balance)
            deposited.text = money(r?.deposited)
            interest.text = money(r?.interest)
        }
        calc()
    }

    // ---------------------------------------------------------------- unit price

    private fun unitPrice(col: LinearLayout) {
        val list = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        col.addView(list, ui.full())
        fun count() = prefs.field("up_count", "2").toIntOrNull()?.coerceIn(2, MAX_ITEMS) ?: 2
        val add = ui.bigButton(s(R.string.calc_add_item), false) {}
        col.addView(add, ui.full(12))
        col.addView(ui.words(s(R.string.calc_unit_price_note), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })

        fun draw() {
            list.removeAllViews()
            val results = ArrayList<Triple<TextView, LinearLayout, Pair<() -> Double?, () -> Tools.Measure>>>()
            var calc: () -> Unit = {}
            for (i in 0 until count()) {
                val box = card(list, s(R.string.calc_item, ('A' + i).toString()))
                if (i >= 2) {
                    // the heading row gets a remove button
                    val heading = list.getChildAt(list.childCount - 2) as TextView
                    list.removeView(heading)
                    val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
                    row.addView(heading, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                    row.addView(ui.icon(org.fossify.commons.R.drawable.ic_cross_vector, s(R.string.calc_remove_item, ('A' + i).toString()), ui.page) {
                        // the items after this one move up
                        for (j in i until count() - 1) listOf("p", "s", "m").forEach { k -> prefs.setField("up_${k}_$j", prefs.field("up_${k}_${j + 1}")) }
                        listOf("p", "s", "m").forEach { k -> prefs.setField("up_${k}_${count() - 1}", "") }
                        prefs.setField("up_count", (count() - 1).toString())
                        draw()
                    })
                    list.addView(row, list.childCount - 1)
                }
                val price = ui.numberField(s(R.string.calc_price), "up_p_$i") { calc() }
                val size = ui.numberField(s(R.string.calc_size), "up_s_$i") { calc() }
                box.addView(ui.pair(ui.labelled(s(R.string.calc_price), price), ui.labelled(s(R.string.calc_size), size)))
                val measure = choice(box, "up_m_$i", Tools.Measure.entries.map { it.name to it.label }, Tools.Measure.G.name) { calc() }
                (box.getChildAt(box.childCount - 1)).layoutParams = ui.full(10)
                val line = ui.words("—", 16f, ui.text, bold = true).apply { setPadding(dp(4), dp(12), dp(4), 0) }
                box.addView(line)
                results.add(Triple(line, box, ({ num(price)?.let { p -> num(size)?.let { sz -> Tools.perBase(p, sz, Tools.Measure.valueOf(measure())) } } }) to { Tools.Measure.valueOf(measure()) }))
            }
            calc = {
                val per = results.map { it.third.first() to it.third.second().kind }
                val best = Tools.cheapest(per)
                results.forEachIndexed { i, (line, box, fns) ->
                    val m = fns.second()
                    val p = per[i].first
                    line.text = if (p == null) "—" else when (m.kind) {
                        2 -> s(R.string.calc_per_each, money(p))
                        0 -> s(R.string.calc_per_weight, money(Tools.perShown(p, m, false)), money(Tools.perShown(p, m, true)))
                        else -> s(R.string.calc_per_volume, money(Tools.perShown(p, m, false)), money(Tools.perShown(p, m, true)))
                    } + if (i == best) "  ·  " + s(R.string.calc_cheapest) else ""
                    line.setTextColor(if (i == best) ui.textAccent else ui.text)
                    box.background = PlentyUi.rounded(a, ui.card, 24, stroke = if (i == best) ui.accent else ui.edge)
                }
            }
            calc()
            add.visibility = if (count() < MAX_ITEMS) View.VISIBLE else View.GONE
        }
        add.setOnClickListener {
            prefs.setField("up_count", (count() + 1).toString())
            draw()
        }
        draw()
    }

    // ---------------------------------------------------------------- trip fuel cost

    private fun fuel(col: LinearLayout) {
        val metric = PlentyRegion.metric(a)
        val cents = metric && prefs.fuelCents
        var calc: () -> Unit = {}
        val input = card(col, null)
        val dist = ui.numberField(s(if (metric) R.string.calc_distance_km else R.string.calc_distance_mi), "fuel_dist") { calc() }
        val use = ui.numberField(s(if (metric) R.string.calc_use_l100 else R.string.calc_use_mpg), "fuel_use") { calc() }
        input.addView(ui.pair(ui.labelled(s(if (metric) R.string.calc_distance_km else R.string.calc_distance_mi), dist), ui.labelled(s(if (metric) R.string.calc_use_l100 else R.string.calc_use_mpg), use)))
        val priceLabel = s(when {
            !metric -> R.string.calc_price_gal
            cents -> R.string.calc_price_cents
            else -> R.string.calc_price_dollars
        })
        val price = ui.numberField(priceLabel, "fuel_price") { calc() }
        input.addView(ui.labelled(priceLabel, price), ui.full(12))
        val both = choice(input, "fuel_both", listOf("one" to s(R.string.calc_one_way), "both" to s(R.string.calc_return_trip)), "one") { calc() }
        (input.getChildAt(input.childCount - 1)).layoutParams = ui.full(12)
        val people = stepper(input, s(R.string.calc_people_sharing), "fuel_people", 1, 99, 1) { calc() }
        val out = card(col, s(R.string.calc_results))
        val fuel = ui.result(out, s(if (metric) R.string.calc_fuel_litres else R.string.calc_fuel_gallons))
        ui.rule(out)
        val cost = ui.result(out, s(R.string.calc_trip_cost), big = true)
        val each = ui.result(out, s(R.string.calc_each))
        calc = {
            val p = num(price)?.let { if (cents) it / 100 else it }
            val r = num(dist)?.let { d -> num(use)?.let { u -> p?.let { pr -> Tools.trip(d, u, pr, both() == "both", people(), metric) } } }
            fuel.text = r?.let { CalcFormat.shown(Calc.format(it.fuel, 1, prefs.grouping)) } ?: "—"
            cost.text = money(r?.cost)
            each.text = money(r?.each)
            (each.parent as View).visibility = if (people() > 1) View.VISIBLE else View.GONE
        }
        calc()
    }

    // ---------------------------------------------------------------- number bases

    private fun bases(col: LinearLayout) {
        val box = card(col, null)
        val bases = listOf(10 to R.string.calc_decimal, 16 to R.string.calc_hex, 2 to R.string.calc_binary, 8 to R.string.calc_octal)
        val fields = HashMap<Int, EditText>()
        var updating = false
        val problem = ui.words("", 13.5f, ui.clearText).apply { setPadding(dp(4), dp(10), dp(4), 0); visibility = View.GONE }
        bases.forEach { (base, label) ->
            val f = EditText(a).apply {
                textSize = 20f
                setTextColor(ui.text)
                hint = "0"
                PlentyUi.readableHint(this, PlentyTheme.mix(ui.card, ui.text, if (ui.dark) 0.08f else 0.05f))
                imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_NEXT or android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI
                isSingleLine = true
                inputType = if (base == 16) InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_FLAG_CAP_CHARACTERS or InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
                else InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_SIGNED
                background = PlentyUi.rounded(a, PlentyTheme.mix(ui.card, ui.text, if (ui.dark) 0.08f else 0.05f), 16, stroke = ui.edge)
                setPadding(dp(14), dp(10), dp(14), dp(10))
                minHeight = dp(52)
                contentDescription = s(label)
                typeface = android.graphics.Typeface.MONOSPACE
            }
            fields[base] = f
            box.addView(ui.labelled(s(label), f), ui.full(if (base == 10) 0 else 10))
        }
        box.addView(problem)
        fun fillFrom(base: Int, text: String) {
            updating = true
            val v = Tools.parseBase(text, base)
            if (text.isBlank()) {
                fields.filterKeys { it != base }.values.forEach { it.setText("") }
                problem.visibility = View.GONE
            } else if (v == null) {
                problem.text = s(R.string.calc_not_base, s(bases.first { it.first == base }.second))
                problem.visibility = View.VISIBLE
            } else {
                problem.visibility = View.GONE
                fields.filterKeys { it != base }.forEach { (b, f) -> f.setText(Tools.showBase(v, b)) }
            }
            updating = false
        }
        fields.forEach { (base, f) ->
            f.addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                override fun afterTextChanged(e: Editable?) {
                    if (updating) return
                    prefs.setField("bases_text", e?.toString().orEmpty())
                    prefs.setField("bases_base", base.toString())
                    fillFrom(base, e?.toString().orEmpty())
                }
            })
        }
        val base = prefs.field("bases_base", "10").toIntOrNull()?.takeIf { it in fields } ?: 10
        updating = true
        fields[base]?.setText(prefs.field("bases_text", "255"))
        updating = false
        fillFrom(base, prefs.field("bases_text", "255"))
        col.addView(ui.words(s(R.string.calc_bases_note), 13f, ui.muted).apply { setPadding(dp(6), dp(10), dp(6), 0) })
    }

    companion object {
        private const val MAX_ITEMS = 6
    }
}
