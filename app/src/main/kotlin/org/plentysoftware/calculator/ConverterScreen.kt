package org.plentysoftware.calculator

import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Typeface
import android.text.Editable
import android.text.TextWatcher
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AlertDialog
import androidx.core.view.ViewCompat
import androidx.core.widget.TextViewCompat
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyListItem
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.list
import org.plentysoftware.ui.listRows
import org.plentysoftware.ui.showPlenty
import java.text.DateFormat
import java.time.LocalDate
import java.time.ZoneId
import java.util.Date

/**
 * The converter: a row of groups (Currency, Length, Weight...), two boxes (type in either one; the other follows),
 * a swap button, saved and recent conversions, and its own keypad sitting low like the calculator's.
 */
class ConverterScreen(private val a: MainActivity) {
    private val ui = CalcUi(a)
    private val prefs = ui.prefs
    private var root: FrameLayout? = null

    private val landscape get() = a.resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE
    private fun dp(v: Int) = ui.dp(v)

    private var groupId: String
        get() = prefs.field(GROUP, Units.LENGTH.id)
        set(v) = prefs.setField(GROUP, v)

    /** What's typed, in the box being typed in ("12.5", "−3", or "" for nothing yet). */
    private var input: String
        get() = prefs.field(INPUT, "1")
        set(v) = prefs.setField(INPUT, v)

    /** Typing in the bottom box (the "to" box) rather than the top one. */
    private var inTo: Boolean
        get() = prefs.field(ACTIVE, "from") == "to"
        set(v) = prefs.setField(ACTIVE, if (v) "to" else "from")

    private var fromText: TextView? = null
    private var toText: TextView? = null
    private var fromCard: View? = null
    private var toCard: View? = null
    private var star: ImageView? = null

    /** Opens the converter with [v] typed in the top box (from the calculator's Convert this). */
    fun start(v: Double) {
        input = Calc.format(v, null, false).replace("−", "-").let { if (it.startsWith("-")) "−" + it.drop(1) else it }
        inTo = false
    }

    fun view(): View {
        val r = FrameLayout(a)
        root = r
        draw()
        return r
    }

    /** The group on screen: one of [Units.GROUPS], or currency from the kept rates (null if there are none). */
    private fun group(): Units.Group? {
        if (groupId != Units.CURRENCY) return Units.group(groupId) ?: Units.LENGTH
        val rates = CalcRates.rates(a)
        if (prefs.currency != CalcPrefs.CURRENCY_ON || rates.isEmpty()) return null
        // your currency is the one in Settings, Format (from the region unless you changed it)
        val local = org.plentysoftware.theme.PlentyRegion.currencyCode(a).takeIf { it in rates } ?: CalcRates.local().takeIf { it in rates } ?: "AUD"
        return Units.currency(rates, CalcRates::name, local, if (local == "USD") "EUR" else "USD")
    }

    private fun fromUnit(g: Units.Group) = g.unit(prefs.field(FROM + g.id, g.from)) ?: g.unit(g.from) ?: g.units.first()
    private fun toUnit(g: Units.Group) = g.unit(prefs.field(TO + g.id, g.to)) ?: g.unit(g.to) ?: g.units.last()

    private fun draw() {
        val r = root ?: return
        r.removeAllViews()
        val top = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        groupPills(top)
        shortcuts(top)
        val g = group()
        if (groupId == Units.CURRENCY && g == null) {
            top.addView(currencyCard(), ui.full(12))
            r.addView(ScrollView(a).apply { addView(top) })
            return
        }
        g!!
        boxes(top, g)
        if (groupId == Units.CURRENCY) {
            top.addView(ratesLine(), ui.full(6))
            if (CalcRates.stale(a)) CalcRates.fetch(a) { new -> if (new && root === r) draw() }
        }
        val pad = keypad(g)
        if (landscape) {
            val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL }
            row.addView(ScrollView(a).apply { addView(top) }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1.1f))
            row.addView(pad, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { marginStart = dp(12) })
            r.addView(row)
        } else {
            val col = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
            col.addView(top)
            col.addView(pad, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f).apply { topMargin = dp(12) })
            r.addView(col)
        }
        update()
    }

    // ---------------------------------------------------------------- the groups and shortcuts

    private fun groupPills(box: LinearLayout) {
        val options = listOf(Units.CURRENCY to a.getString(R.string.calc_currency)) + Units.GROUPS.map { it.id to it.name }
        ui.pills(box, options, groupId, scroll = true) { id ->
            groupId = id
            draw()
        }
        // the picked group in view, not off to the side
        val scroll = box.getChildAt(box.childCount - 1) as? HorizontalScrollView
        scroll?.post {
            val row = scroll.getChildAt(0) as? LinearLayout ?: return@post
            val i = options.indexOfFirst { it.first == groupId }
            row.getChildAt(i)?.let { v -> scroll.scrollTo(maxOf(0, v.left - dp(16)), 0) }
        }
    }

    /** Saved conversions (with a star) then recent ones, as small pills: tap one to go straight to it. */
    private fun shortcuts(box: LinearLayout) {
        val saved = prefs.saved
        val recent = prefs.recent.filterNot { it in saved }
        val all = saved.map { it to true } + recent.map { it to false }
        val shown = all.mapNotNull { (key, isSaved) -> label(key)?.let { Triple(key, it, isSaved) } }
        if (shown.isEmpty()) return
        val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL }
        shown.take(MAX_SAVED + MAX_RECENT).forEach { (key, text, isSaved) ->
            val v = ui.words((if (isSaved) "★ " else "") + text, 13f, ui.muted, bold = isSaved).apply {
                gravity = Gravity.CENTER
                minHeight = dp(36)
                setPadding(dp(12), 0, dp(12), 0)
                maxLines = 1
                background = ui.ripple(ui.card, 18, stroke = ui.edge)
                contentDescription = a.getString(if (isSaved) R.string.calc_saved_conversion else R.string.calc_recent_conversion, text)
                setOnClickListener {
                    val p = key.split("|")
                    groupId = p[0]
                    prefs.setField(FROM + p[0], p[1])
                    prefs.setField(TO + p[0], p[2])
                    draw()
                }
            }
            ui.button(v)
            row.addView(v, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) })
        }
        box.addView(HorizontalScrollView(a).apply { isHorizontalScrollBarEnabled = false; addView(row) }, ui.full(8))
    }

    /** "cm → in" for a stored conversion, or null if it's no longer one (a currency without rates). */
    private fun label(key: String): String? {
        val p = key.split("|")
        if (p.size != 3) return null
        val g = if (p[0] == Units.CURRENCY) {
            val rates = CalcRates.rates(a)
            if (rates.isEmpty() || prefs.currency != CalcPrefs.CURRENCY_ON) return null
            Units.currency(rates, CalcRates::name, p[1], p[2])
        } else Units.group(p[0])
        g ?: return null
        val f = g.unit(p[1]) ?: return null
        val t = g.unit(p[2]) ?: return null
        return "${f.symbol} → ${t.symbol}"
    }

    private fun key(g: Units.Group) = "${g.id}|${fromUnit(g).id}|${toUnit(g).id}"

    private fun remember(g: Units.Group) {
        val k = key(g)
        prefs.recent = (listOf(k) + prefs.recent.filterNot { it == k }).take(MAX_RECENT)
    }

    // ---------------------------------------------------------------- the two boxes

    private fun boxes(box: LinearLayout, g: Units.Group) {
        val stack = FrameLayout(a)
        val col = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        val (fc, ft) = valueCard(g, false)
        val (tc, tt) = valueCard(g, true)
        fromCard = fc; fromText = ft; toCard = tc; toText = tt
        col.addView(fc, ui.full())
        col.addView(tc, ui.full(8))
        stack.addView(col)
        // swap sits between the two boxes, on the right
        val swap = ui.icon(R.drawable.calc_ic_swap, a.getString(R.string.calc_swap), ui.accent, ui.onAccent) { v ->
            tap(v)
            swap(g)
        }.apply { background = ui.ripple(ui.accent, 24) }
        stack.addView(swap, FrameLayout.LayoutParams(dp(48), dp(48), Gravity.END or Gravity.CENTER_VERTICAL).apply { marginEnd = dp(14) })
        box.addView(stack, ui.full(12))

        // Save, Copy, Use in calculator
        val actions = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        star = ui.icon(org.fossify.commons.R.drawable.ic_star_outline_vector, a.getString(R.string.calc_save_conversion), ui.page) { tap(it); toggleSaved(g) }
        actions.addView(star)
        actions.addView(ui.icon(org.fossify.commons.R.drawable.ic_copy_vector, a.getString(R.string.calc_copy_result), ui.page) { tap(it); ui.copy(resultText()) })
        actions.addView(View(a), LinearLayout.LayoutParams(0, 1, 1f))
        actions.addView(ui.words(a.getString(R.string.calc_use_in_calculator), 14f, ui.textAccent, bold = true).apply {
            gravity = Gravity.CENTER
            minHeight = dp(44)
            setPadding(dp(12), 0, dp(12), 0)
            background = ui.ripple(ui.page, 16)
            setOnClickListener {
                tap(it)
                result(g)?.takeIf { v -> !v.isNaN() && !v.isInfinite() }?.let(a::useInCalculator)
            }
            ui.button(this)
        })
        box.addView(actions, ui.full(4))
        paintStar(g)
    }

    /** One box: the unit (tap to change it) over the number (tap to type in this box). */
    private fun valueCard(g: Units.Group, isTo: Boolean): Pair<View, TextView> {
        val u = if (isTo) toUnit(g) else fromUnit(g)
        val card = LinearLayout(a).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(10), dp(76), dp(12))
            isClickable = true
            isFocusable = true
            setOnClickListener {
                tap(it)
                if (inTo != isTo) {
                    // the number shown in this box becomes what's typed
                    val shown = if (isTo) result(g) else number()
                    inTo = isTo
                    input = shown?.takeIf { v -> !v.isNaN() && !v.isInfinite() }?.let { v -> plain(v) } ?: ""
                    paintCards()
                    update()
                }
            }
        }
        ui.button(card)
        val unitBtn = ui.words("${u.name} (${u.symbol})", 14f, ui.textAccent, bold = true).apply {
            maxLines = 1
            ellipsize = android.text.TextUtils.TruncateAt.END
            minHeight = dp(36)
            gravity = Gravity.CENTER_VERTICAL
            setCompoundDrawablesRelativeWithIntrinsicBounds(0, 0, R.drawable.calc_ic_down, 0)
            compoundDrawablePadding = dp(4)
            TextViewCompat.setCompoundDrawableTintList(this, ColorStateList.valueOf(ui.textAccent))
            contentDescription = a.getString(if (isTo) R.string.calc_to_unit else R.string.calc_from_unit, u.name)
            setOnClickListener { tap(it); pickUnit(g, isTo) }
        }
        ui.button(unitBtn)
        card.addView(unitBtn, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val value = TextView(a).apply {
            maxLines = 1
            includeFontPadding = false
            setTextColor(ui.text)
            gravity = Gravity.START or Gravity.CENTER_VERTICAL
        }
        card.addView(value, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(if (landscape) 40 else 52)).apply { topMargin = dp(2) })
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(value, 16, if (landscape) 32 else 40, 2, TypedValue.COMPLEX_UNIT_SP)
        return card to value
    }

    private fun paintCards() {
        listOf(fromCard to false, toCard to true).forEach { (c, isTo) ->
            val on = isTo == inTo
            c?.background = ui.ripple(ui.card, 24, stroke = if (on) ui.accent else ui.edge)
            (c?.background as? android.graphics.drawable.RippleDrawable)?.let { rd ->
                (rd.getDrawable(0) as? android.graphics.drawable.GradientDrawable)?.setStroke(dp(if (on) 2 else 1), if (on) ui.accent else ui.edge)
            }
            c?.isSelected = on
            c?.let { ViewCompat.setStateDescription(it, if (on) a.getString(R.string.calc_typing_here) else null) }
        }
    }

    /** What's typed, as a number (null when nothing is). */
    private fun number(): Double? = input.replace("−", "-").takeIf { it.isNotEmpty() && it != "-" }?.toDoubleOrNull()

    /** The other box's number. */
    private fun result(g: Units.Group): Double? {
        val v = number() ?: return null
        val f = fromUnit(g)
        val t = toUnit(g)
        return if (inTo) Units.convert(v, t, f) else Units.convert(v, f, t)
    }

    private fun resultText(): String = (if (inTo) fromText else toText)?.text?.toString().orEmpty()

    /** A number as typed text: no grouping, no E, up to 10 places. */
    private fun plain(v: Double): String {
        val s = Calc.format(v, null, false)
        return if (s.contains('E')) java.math.BigDecimal(v).round(java.math.MathContext(15)).stripTrailingZeros().toPlainString().let { if (it.startsWith("-")) "−" + it.drop(1) else it } else s
    }

    /** What's typed, as it reads: 1,284.5 (the commas only if they're on). */
    private fun typedShown(): String {
        if (input.isEmpty()) return "0"
        val neg = input.startsWith("−")
        val body = input.removePrefix("−")
        val whole = body.substringBefore('.')
        val rest = if (body.contains('.')) "." + body.substringAfter('.') else ""
        val grouped = if (prefs.grouping && whole.length > 3) whole.reversed().chunked(3).joinToString(",").reversed() else whole
        // in the region's marks: 1.284,5 in Germany
        return CalcFormat.shown((if (neg) "−" else "") + grouped + rest)
    }

    private fun update() {
        val g = group() ?: return
        val typed = if (inTo) toText else fromText
        val other = if (inTo) fromText else toText
        typed?.text = typedShown()
        typed?.setTextColor(if (input.isEmpty()) ui.muted else ui.text)
        val r = result(g)
        other?.text = when {
            r == null -> "0"
            r.isNaN() -> "—"
            r.isInfinite() -> a.getString(R.string.calc_too_big)
            groupId == Units.CURRENCY -> CalcFormat.shown(Calc.format(r, prefs.placesOrNull ?: 2, prefs.grouping))
            else -> CalcFormat.shown(Calc.format(r, prefs.placesOrNull, prefs.grouping))
        }
        other?.setTextColor(ui.text)
        val f = fromUnit(g)
        val t = toUnit(g)
        fromText?.contentDescription = "${fromText?.text} ${f.name}"
        toText?.contentDescription = "${toText?.text} ${t.name}"
        paintCards()
    }

    private fun swap(g: Units.Group) {
        val f = fromUnit(g).id
        prefs.setField(FROM + g.id, toUnit(g).id)
        prefs.setField(TO + g.id, f)
        remember(g)
        draw()
    }

    private fun toggleSaved(g: Units.Group) {
        val k = key(g)
        val saved = prefs.saved
        if (k in saved) {
            prefs.saved = saved - k
            a.toast(R.string.calc_conversion_unsaved)
        } else {
            if (saved.size >= MAX_SAVED) {
                a.toast(a.getString(R.string.calc_saved_full, MAX_SAVED))
                return
            }
            prefs.saved = saved + k
            a.toast(R.string.calc_conversion_saved)
        }
        draw()
    }

    private fun paintStar(g: Units.Group) {
        val on = key(g) in prefs.saved
        star?.setImageResource(if (on) org.fossify.commons.R.drawable.ic_star_vector else org.fossify.commons.R.drawable.ic_star_outline_vector)
        star?.contentDescription = a.getString(if (on) R.string.calc_unsave_conversion else R.string.calc_save_conversion)
    }

    /**
     * The list of units for one box, in the same look as every Plenty picker (a tick on the one in use), with a search
     * box when it's a long list (currencies).
     */
    private fun pickUnit(g: Units.Group, isTo: Boolean) {
        val current = if (isTo) toUnit(g) else fromUnit(g)
        val title = a.getString(if (isTo) R.string.calc_convert_to else R.string.calc_convert_from)
        fun pick(u: Units.Unit) {
            prefs.setField((if (isTo) TO else FROM) + g.id, u.id)
            remember(g)
            draw()
        }
        fun items(q: String) = g.units.filter { q.isEmpty() || it.name.lowercase().contains(q) || it.symbol.lowercase().contains(q) || it.id.lowercase().contains(q) }
            .map { u -> PlentyListItem(u.name, u.symbol, picked = u === current) { pick(u) } }
        if (g.units.size <= 12) {
            PlentyDialogs.list(a, title, null, items(""))
            return
        }
        val col = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL; setPadding(0, dp(4), 0, dp(4)) }
        val list = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        var dialog: AlertDialog? = null
        val behind = PlentyTheme.mix(ui.card, ui.text, 0.06f)
        val search = EditText(a).apply {
            hint = a.getString(R.string.calc_search_units)
            contentDescription = hint
            isSingleLine = true
            inputType = android.text.InputType.TYPE_CLASS_TEXT or android.text.InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_SEARCH or android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI
            setTextColor(ui.text)
            PlentyUi.readableHint(this, behind)
            background = PlentyUi.rounded(a, behind, 20, stroke = ui.edge)
            setPadding(dp(14), 0, dp(14), 0)
            minHeight = dp(48)
        }
        fun fill() {
            list.removeAllViews()
            val found = items(search.text.toString().trim().lowercase())
            if (found.isEmpty()) {
                list.addView(ui.words(a.getString(R.string.calc_no_units), 14f, ui.muted).apply { setPadding(dp(24), dp(16), dp(24), dp(16)) })
                return
            }
            list.addView(PlentyDialogs.listRows(a, found) { item ->
                dialog?.dismiss()
                item.onPick()
            })
        }
        search.addTextChangedListener(object : TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: Editable?) = fill()
        })
        col.addView(search, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply {
            marginStart = dp(20)
            marginEnd = dp(20)
            bottomMargin = dp(6)
        })
        col.addView(list, ui.full())
        fill()
        dialog = AlertDialog.Builder(a)
            .setTitle(title)
            .setView(ScrollView(a).apply { addView(col) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(a)
    }

    // ---------------------------------------------------------------- currency

    /** Currency off (or never turned on), or its rates not here yet. */
    private fun currencyCard(): View {
        val card = ui.cardBox(20)
        val state = prefs.currency
        if (state != CalcPrefs.CURRENCY_ON) {
            card.addView(ui.words(a.getString(R.string.calc_currency_off_title), 20f, ui.text, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) })
            card.addView(ui.words(a.getString(R.string.calc_currency_off_text), 15f, ui.text).apply { setPadding(0, dp(8), 0, dp(16)) })
            card.addView(ui.bigButton(a.getString(R.string.calc_turn_on), true) {
                prefs.currency = CalcPrefs.CURRENCY_ON
                // fetch first, so the card shows "Getting today's rates" rather than a failure
                CalcRates.fetch(a) { if (root != null) draw() }
                draw()
            }, ui.full())
            if (state == CalcPrefs.CURRENCY_ASK) card.addView(ui.bigButton(a.getString(R.string.calc_keep_off), false) {
                prefs.currency = CalcPrefs.CURRENCY_OFF
                draw()
            }, ui.full(8))
            return card
        }
        if (CalcRates.busy) {
            val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            row.addView(ProgressBar(a).apply { isIndeterminate = true; indeterminateTintList = ColorStateList.valueOf(ui.accent) }, LinearLayout.LayoutParams(dp(32), dp(32)).apply { marginEnd = dp(14) })
            row.addView(ui.words(a.getString(R.string.calc_rates_getting), 16f))
            card.addView(row)
            return card
        }
        card.addView(ui.words(a.getString(R.string.calc_rates_failed_title), 18f, ui.text, bold = true))
        card.addView(ui.words(a.getString(R.string.calc_rates_failed), 15f).apply { setPadding(0, dp(8), 0, dp(16)) })
        card.addView(ui.bigButton(a.getString(R.string.calc_try_again), true) {
            CalcRates.fetch(a) { draw() }
            draw()
        }, ui.full())
        return card
    }

    /** "Rates from 5 Dec 2026, Frankfurter (central bank rates). Tap to update." */
    private fun ratesLine(): View {
        val date = CalcRates.date(a).let {
            try {
                DateFormat.getDateInstance(DateFormat.MEDIUM).format(Date.from(LocalDate.parse(it).atStartOfDay(ZoneId.systemDefault()).toInstant()))
            } catch (_: Exception) {
                it
            }
        }
        return ui.words(a.getString(R.string.calc_rates_from, date), 13f, ui.muted).apply {
            setPadding(dp(4), dp(8), dp(4), dp(8))
            minHeight = dp(40)
            gravity = Gravity.CENTER_VERTICAL
            background = ui.ripple(ui.page, 12)
            contentDescription = a.getString(R.string.calc_rates_from, date) + ". " + a.getString(R.string.calc_rates_update)
            setOnClickListener {
                a.toast(R.string.calc_rates_updating)
                CalcRates.fetch(a) { new ->
                    a.toast(if (new) R.string.calc_rates_updated else R.string.calc_rates_failed_short)
                    if (root != null) draw()
                }
            }
            ui.button(this)
        }
    }

    // ---------------------------------------------------------------- the keypad

    private fun tap(v: View) {
        if (prefs.vibrate) v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
    }

    private fun keypad(g: Units.Group): View {
        class K(val label: String, val spoken: String?, val icon: Int = 0, val kind: Int = 0, val press: () -> Unit)
        val keys = listOf(
            K("7", null) { digit("7") }, K("8", null) { digit("8") }, K("9", null) { digit("9") },
            K("", a.getString(R.string.calc_delete), R.drawable.calc_ic_backspace, 1) { if (input.isNotEmpty()) input = input.dropLast(1).let { if (it == "−") "" else it } },
            K("4", null) { digit("4") }, K("5", null) { digit("5") }, K("6", null) { digit("6") },
            K("AC", a.getString(R.string.calc_clear), kind = 2) { input = "" },
            K("1", null) { digit("1") }, K("2", null) { digit("2") }, K("3", null) { digit("3") },
            K("", a.getString(R.string.calc_copy_result), org.fossify.commons.R.drawable.ic_copy_vector, 1) { ui.copy(resultText()) },
            K("±", a.getString(R.string.calc_plus_minus), kind = 1) { input = if (input.startsWith("−")) input.drop(1) else "−$input" },
            K("0", null) { digit("0") },
            K(CalcFormat.decimal.toString(), a.getString(if (CalcFormat.decimal == ',') R.string.calc_comma else R.string.calc_point)) {
                if (!input.contains('.')) input = if (input.isEmpty() || input == "−") input + "0." else "$input."
            },
            K("", a.getString(R.string.calc_swap), R.drawable.calc_ic_swap, 3) { swap(g) },
        )
        val col = LinearLayout(a).apply { orientation = LinearLayout.VERTICAL }
        val gap = dp(if (landscape) 8 else 10)
        keys.chunked(4).forEachIndexed { r, rowKeys ->
            val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; isBaselineAligned = false }
            rowKeys.forEachIndexed { c, k ->
                val (bg, fg) = when (k.kind) {
                    1 -> ui.opBg to ui.opText
                    2 -> ui.clearBg to ui.clearText
                    3 -> ui.accent to ui.onAccent
                    else -> ui.card to ui.text
                }
                val v: View = if (k.icon != 0) ImageView(a).apply {
                    setImageResource(k.icon)
                    imageTintList = ColorStateList.valueOf(fg)
                    scaleType = ImageView.ScaleType.CENTER
                } else TextView(a).apply {
                    text = k.label
                    gravity = Gravity.CENTER
                    setTextColor(fg)
                    includeFontPadding = false
                    textSize = if (k.kind == 0) 26f else 21f
                    if (k.kind != 0) setTypeface(typeface, Typeface.BOLD)
                }
                v.background = ui.ripple(bg, 22, stroke = ui.edge)
                v.isClickable = true
                v.isFocusable = true
                v.contentDescription = k.spoken ?: k.label
                ui.button(v)
                v.setOnClickListener {
                    tap(it)
                    val before = input
                    k.press()
                    if (k.icon == R.drawable.calc_ic_swap) return@setOnClickListener
                    if (before != input) {
                        if (before.isEmpty()) remember(g)
                        update()
                    }
                }
                row.addView(v, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { if (c > 0) marginStart = gap })
            }
            col.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f).apply { if (r > 0) topMargin = gap })
        }
        return col
    }

    private fun digit(d: String) {
        val digits = input.count { it.isDigit() }
        if (digits >= 15) return
        input = when (input) {
            "0" -> d
            "−0" -> "−$d"
            else -> input + d
        }
    }

    companion object {
        const val MAX_SAVED = 20
        const val MAX_RECENT = 8
        private const val GROUP = "conv_group"
        private const val INPUT = "conv_input"
        private const val ACTIVE = "conv_active"
        private const val FROM = "conv_from_"
        private const val TO = "conv_to_"
    }
}
