package org.plentysoftware.calculator

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.res.ColorStateList
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.RippleDrawable
import android.text.Editable
import android.text.InputType
import android.text.TextWatcher
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.EditText
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.accessibility.AccessibilityNodeInfoCompat
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.toast
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyUi

/** The calculator's colours and the small pieces its screens are built from (cards, fields, result rows, pills). */
class CalcUi(val a: Activity) {
    val prefs = CalcPrefs(a)
    val page get() = a.getProperBackgroundColor()
    val card get() = PlentyUi.cardColor(a)
    val text get() = a.getProperTextColor()
    val muted get() = PlentyTheme.mix(text, page, 0.38f)
    val accent get() = PlentyTheme.buttonColor(a)
    val onAccent get() = PlentyTheme.onColor(accent)
    val hc get() = PlentyTheme.highContrast(a)
    val simple get() = PlentyTheme.isSimple(a)
    val dark get() = PlentyTheme.isDark(a)
    val opBg get() = if (simple) card else PlentyTheme.mix(card, accent, if (dark) 0.30f else 0.22f)
    val opText get() = PlentyTheme.readableAccent(accent, opBg, true)
    val sciBg get() = PlentyTheme.mix(page, accent, if (dark) 0.16f else 0.10f)
    val clearBg get() = PlentyTheme.mix(card, 0xFFE5534B.toInt(), if (dark) 0.30f else 0.20f)
    val clearText get() = PlentyTheme.readableAccent(0xFFC23A2E.toInt(), clearBg, true)
    val textAccent get() = PlentyTheme.readableAccent(accent, card, true)
    val edge get() = if (hc || simple) muted else 0

    fun dp(v: Int) = PlentyUi.dp(a, v)

    fun ripple(color: Int, radius: Int, stroke: Int = 0): RippleDrawable {
        val r = PlentyTheme.mix(color, if (PlentyTheme.luminance(color) > 0.5) Color.BLACK else Color.WHITE, 0.18f)
        return RippleDrawable(ColorStateList.valueOf(r), PlentyUi.rounded(a, color, radius, stroke = stroke), null)
    }

    /** Says a view is a button to screen readers. */
    fun button(v: View) {
        ViewCompat.setAccessibilityDelegate(v, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.Button"
            }
        })
    }

    fun words(s: CharSequence, size: Float = 15f, color: Int = text, bold: Boolean = false) = TextView(a).apply {
        text = s
        textSize = size
        setTextColor(color)
        if (bold) setTypeface(typeface, Typeface.BOLD)
    }

    /** A rounded card holding a column of things. */
    fun cardBox(pad: Int = 16) = LinearLayout(a).apply {
        orientation = LinearLayout.VERTICAL
        setPadding(dp(pad), dp(pad - 2), dp(pad), dp(pad))
        background = PlentyUi.rounded(a, card, 24, stroke = edge)
    }

    /** A small heading above a card. */
    fun heading(s: String) = words(s, 14f, muted, bold = true).apply {
        setPadding(dp(6), dp(18), dp(6), dp(8))
        ViewCompat.setAccessibilityHeading(this, true)
    }

    fun full(top: Int = 0) = LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(top) }

    /**
     * A number box with a label over it. [key] keeps what's typed between visits. [onChange] runs on every change.
     * Typed sums work too (100/3, 2*45.5), worked out as you go.
     */
    fun numberField(label: String, key: String, default: String = "", hint: String = "0", whole: Boolean = false, onChange: () -> Unit): EditText {
        // inside apply, "text" would be the box's own text
        val ink = text
        val behind = PlentyTheme.mix(card, ink, if (dark) 0.08f else 0.05f)
        val field = EditText(a).apply {
            setText(prefs.field(key, default))
            this.hint = hint
            setTextColor(ink)
            // the hint reads at 4.5:1 on the box (WCAG 2.2 AA)
            PlentyUi.readableHint(this, behind)
            textSize = 20f
            isSingleLine = true
            inputType = if (whole) InputType.TYPE_CLASS_NUMBER else InputType.TYPE_CLASS_NUMBER or InputType.TYPE_NUMBER_FLAG_DECIMAL
            // Next moves to the following box; the last one closes the keyboard
            imeOptions = android.view.inputmethod.EditorInfo.IME_ACTION_NEXT or android.view.inputmethod.EditorInfo.IME_FLAG_NO_EXTRACT_UI
            background = PlentyUi.rounded(a, behind, 16, stroke = edge)
            setPadding(dp(14), dp(10), dp(14), dp(10))
            minHeight = dp(52)
            contentDescription = label
            addTextChangedListener(object : TextWatcher {
                override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
                override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
                override fun afterTextChanged(s: Editable?) {
                    prefs.setField(key, s?.toString().orEmpty())
                    onChange()
                }
            })
        }
        field.tag = label
        return field
    }

    /** A label and its number box, side by side or stacked. */
    fun labelled(label: String, field: View, note: String? = null) = LinearLayout(a).apply {
        orientation = LinearLayout.VERTICAL
        addView(words(label, 14f, muted, bold = true).apply { setPadding(dp(4), 0, 0, dp(6)) })
        addView(field, full())
        if (note != null) addView(words(note, 12.5f, muted).apply { setPadding(dp(4), dp(4), 0, 0) })
    }

    /** Two things side by side, sharing the width. */
    fun pair(left: View, right: View) = LinearLayout(a).apply {
        orientation = LinearLayout.HORIZONTAL
        isBaselineAligned = false
        addView(left, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        addView(right, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f).apply { marginStart = dp(12) })
    }

    /** A result: its name on the left, the number on the right. Tap to copy the number. Returns the number's view. */
    fun result(box: LinearLayout, label: String, big: Boolean = false): TextView {
        val row = LinearLayout(a).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(4), dp(if (big) 10 else 7), dp(4), dp(if (big) 10 else 7))
            minimumHeight = dp(48)
            background = ripple(card, 12)
        }
        row.addView(words(label, if (big) 16f else 15f, if (big) text else muted, bold = big), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val value = words("—", if (big) 26f else 18f, if (big) textAccent else text, bold = true).apply { gravity = Gravity.END }
        row.addView(value, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(12) })
        row.isClickable = true
        row.setOnClickListener { copy(value.text.toString()) }
        row.contentDescription = label
        ViewCompat.setAccessibilityDelegate(row, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.contentDescription = "$label: ${value.text}"
                info.addAction(AccessibilityNodeInfoCompat.AccessibilityActionCompat(AccessibilityNodeInfoCompat.ACTION_CLICK, a.getString(R.string.calc_copy_it)))
            }
        })
        box.addView(row, full())
        return value
    }

    /** A thin line between groups of results. */
    fun rule(box: LinearLayout) = box.addView(View(a).apply { setBackgroundColor(PlentyTheme.mix(text, card, 0.88f)) },
        LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, maxOf(1, dp(1))).apply { topMargin = dp(6); bottomMargin = dp(6) })

    /**
     * Pills to pick one of [options] (id to label). [onPick] gets the id. Returns a function that changes which is
     * picked.
     */
    fun pills(box: ViewGroup, options: List<Pair<String, String>>, selected: String, scroll: Boolean = false, onPick: (String) -> Unit): (String) -> Unit {
        // not lined up by their words' baseline: with large text a two-line pill would sit lower than its neighbour
        val row = LinearLayout(a).apply { orientation = LinearLayout.HORIZONTAL; isBaselineAligned = false }
        val views = ArrayList<Pair<String, TextView>>()
        fun paint(sel: String) = views.forEach { (id, v) ->
            val on = id == sel
            v.background = ripple(if (on) accent else opBg, 20, stroke = if (on) 0 else edge)
            v.setTextColor(if (on) onAccent else opText)
            v.isSelected = on
        }
        options.forEach { (id, label) ->
            val v = words(label, 14f, opText, bold = true).apply {
                gravity = Gravity.CENTER
                minHeight = dp(if (PlentyTheme.bigTouch(a)) 48 else 42)
                setPadding(dp(14), dp(6), dp(14), dp(6))
                // a row that shares the width can wrap onto two lines (large text); a scrolling row never needs to
                maxLines = if (scroll) 1 else 2
                ellipsize = android.text.TextUtils.TruncateAt.END
                isClickable = true
                isFocusable = true
                setOnClickListener {
                    paint(id)
                    onPick(id)
                }
            }
            button(v)
            views.add(id to v)
            row.addView(v, if (scroll) LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginEnd = dp(8) }
            else LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { if (views.size > 1) marginStart = dp(8) })
        }
        paint(selected)
        if (scroll) box.addView(HorizontalScrollView(a).apply { isHorizontalScrollBarEnabled = false; addView(row) }, full())
        else box.addView(row, full())
        return ::paint
    }

    /** A filled or plain button. */
    fun bigButton(label: String, filled: Boolean, onClick: () -> Unit) = words(label, 16f, if (filled) onAccent else textAccent, bold = true).apply {
        gravity = Gravity.CENTER
        minHeight = dp(52)
        setPadding(dp(18), 0, dp(18), 0)
        background = ripple(if (filled) accent else opBg, 24, stroke = if (filled) 0 else edge)
        isClickable = true
        isFocusable = true
        setOnClickListener { onClick() }
        button(this)
    }

    fun icon(res: Int, description: String, bg: Int = card, tint: Int = PlentyTheme.readableAccent(accent, bg, true), onClick: (View) -> Unit) = ImageView(a).apply {
        setImageResource(res)
        imageTintList = ColorStateList.valueOf(tint)
        scaleType = ImageView.ScaleType.CENTER
        contentDescription = description
        background = ripple(bg, 14)
        // 48dp: big enough to tap (WCAG 2.5.8 asks 24, Android 48)
        layoutParams = LinearLayout.LayoutParams(dp(48), dp(48))
        setOnClickListener { onClick(it) }
        button(this)
    }

    /** An answer for the screen: a fraction if that's on and it is one, otherwise the number. */
    fun show(v: Double, places: Int? = prefs.placesOrNull, group: Boolean = prefs.grouping): String {
        if (v.isNaN()) return "—"
        if (prefs.fractions) Fractions.of(v)?.let { return CalcFormat.shown(Fractions.show(it, prefs.mixed, group)) }
        return CalcFormat.shown(Calc.format(v, places, group))
    }

    /** Money: always 2 places, with the sign of the currency in Settings, Format ($ in Australia, € in Germany). */
    fun money(v: Double): String {
        if (v.isNaN() || v.isInfinite()) return "—"
        val c = Tools.cents(v)
        return (if (c < 0) "−" else "") + moneySign(a) + CalcFormat.shown(Calc.format(kotlin.math.abs(c), 2, prefs.grouping))
    }

    fun copy(s: String) {
        if (s.isEmpty() || s == "—") return
        val plain = s.replace("−", "-")
        try {
            (a.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager)?.setPrimaryClip(ClipData.newPlainText(a.getString(R.string.app_name), plain))
        } catch (_: Exception) {
            return
        }
        a.toast(a.getString(R.string.calc_copied, plain))
    }

    companion object {
        /**
         * The currency sign for money in the tools: Format's currency, written as the region writes it ("$" for
         * Australian dollars in Australia, "A$" elsewhere, "€" for euros).
         */
        fun moneySign(c: Context): String = try {
            val code = org.plentysoftware.theme.PlentyRegion.currencyCode(c)
            java.util.Currency.getInstance(code).getSymbol(java.util.Locale("en", org.plentysoftware.theme.PlentyRegion.country(c)))
        } catch (_: Exception) {
            "$"
        }

        /**
         * A number from a box: plain ("1,284.50", "−3") or a sum ("100/3"), as the calculator would work it out.
         * Null when it's empty or not a number.
         */
        fun number(s: String?): Double? {
            // in the region's marks (1.284,5 in Germany) back to how the calculator reads numbers
            val t = CalcFormat.toPlain(s?.trim().orEmpty())
            if (t.isEmpty()) return null
            t.replace(",", "").toDoubleOrNull()?.let { return it }
            val keys = (Calc.fromText(t) as? Calc.Pasted.Keys)?.keys ?: return null
            return try {
                Calc.evaluate(keys, true)
            } catch (_: Exception) {
                null
            }
        }
    }
}
