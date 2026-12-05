package org.plentysoftware.calculator

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.content.res.ColorStateList
import android.content.res.Configuration
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.RippleDrawable
import android.os.Bundle
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.HapticFeedbackConstants
import android.view.View
import android.view.ViewGroup
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.widget.TextViewCompat
import com.google.android.material.bottomsheet.BottomSheetDialog
import org.plentysoftware.theme.PlentyTheme
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.PlentyUi
import org.plentysoftware.ui.showPlenty
import org.fossify.commons.activities.BaseSimpleActivity
import org.fossify.commons.extensions.getProperBackgroundColor
import org.fossify.commons.extensions.getProperTextColor
import org.fossify.commons.extensions.setNavigationBarAppearance
import org.fossify.commons.extensions.setStatusBarAppearance
import org.fossify.commons.extensions.toast
import java.text.DateFormat
import java.util.Date

abstract class CalcBaseActivity : BaseSimpleActivity() {
    override fun getAppIconIDs() = arrayListOf(R.mipmap.ic_launcher)
    override fun getAppLauncherName() = getString(R.string.app_launcher_name)
    override fun getRepositoryName() = null
}

/**
 * Plenty Calculator. A top bar like every Plenty app's, with a menu to pick what the screen shows: Basic or
 * Scientific (the display card, then the keys), the Converter, or one of the tools. In Basic or Scientific, turned
 * on its side, every key shows at once.
 */
class MainActivity : CalcBaseActivity() {
    private val prefs by lazy { CalcPrefs(this) }
    private val ui by lazy { CalcUi(this) }
    private var mode = Mode.BASIC
    private val converter by lazy { ConverterScreen(this) }
    private val keys = ArrayList<String>()
    private var answer = 0.0
    private var shownAnswer = false
    private var doneSum = ""
    private var problem: String? = null
    private var second = false

    private lateinit var exprLine: TextView
    private lateinit var resultLine: TextView
    private lateinit var earlierLine: TextView
    private lateinit var angleChip: TextView
    private lateinit var displayBox: LinearLayout
    private var displayHead: View? = null
    private lateinit var memoryChip: TextView
    /** How tight the display is: 0 roomy, 1 tight (no Earlier line, smaller), 2 very tight (one line, no DEG chip). -1: not measured yet. */
    private var fit = -1
    private val secondKeys = ArrayList<Pair<TextView, Pair<String, String>>>()
    private var angleKey: TextView? = null

    private val landscape get() = resources.configuration.orientation == Configuration.ORIENTATION_LANDSCAPE

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        keys.addAll(savedInstanceState?.getStringArrayList("keys") ?: prefs.keys)
        answer = savedInstanceState?.getDouble("answer") ?: prefs.ans
        shownAnswer = savedInstanceState?.getBoolean("shown") ?: false
        doneSum = savedInstanceState?.getString("sum") ?: ""
        // turned on its side mid-sum: "Can't divide by 0" and the 2nd keys stay as they were
        problem = savedInstanceState?.getString("problem")
        second = savedInstanceState?.getBoolean("second") ?: false
        // a sum saved by an older version, or left far too long, is cut back rather than slowing every key
        while (keys.size > Calc.MAX_KEYS) keys.removeAt(keys.size - 1)
        // a shortcut, the Quick Settings tile or the widget can ask for a mode; otherwise the Start in setting decides
        // (only on a fresh start: turned sideways, it stays on whatever was picked since)
        mode = if (savedInstanceState != null) prefs.mode else modeFrom(intent) ?: prefs.startMode
        prefs.mode = mode
        build()
        org.plentysoftware.welcome.PlentyWelcome.maybeShow(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        modeFrom(intent)?.let { switchTo(it) }
    }

    private fun modeFrom(i: Intent?) = Mode.of(i?.getStringExtra(Mode.EXTRA))

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putStringArrayList("keys", keys)
        outState.putDouble("answer", answer)
        outState.putBoolean("shown", shownAnswer)
        outState.putString("sum", doneSum)
        outState.putString("problem", problem)
        outState.putBoolean("second", second)
    }

    override fun onResume() {
        super.onResume()
        // colours or settings may have changed in Settings
        build()
        window.setStatusBarAppearance(PlentyTheme.shownBarColor(this))
        window.setNavigationBarAppearance(getProperBackgroundColor())
    }

    override fun onPause() {
        super.onPause()
        prefs.keys = keys
        prefs.ans = answer
    }

    // ---------------------------------------------------------------- colours

    private val page get() = getProperBackgroundColor()
    private val card get() = PlentyUi.cardColor(this)
    private val text get() = getProperTextColor()
    private val muted get() = PlentyTheme.mix(text, page, 0.38f)
    private val accent get() = PlentyTheme.buttonColor(this)
    private val hc get() = PlentyTheme.highContrast(this)
    private val opBg get() = if (PlentyTheme.isSimple(this)) card else PlentyTheme.mix(card, accent, if (PlentyTheme.isDark(this)) 0.30f else 0.22f)
    private val opText get() = PlentyTheme.readableAccent(accent, opBg, true)
    private val sciBg get() = PlentyTheme.mix(page, accent, if (PlentyTheme.isDark(this)) 0.16f else 0.10f)
    private val clearBg get() = PlentyTheme.mix(card, 0xFFE5534B.toInt(), if (PlentyTheme.isDark(this)) 0.30f else 0.20f)
    private val clearText get() = PlentyTheme.readableAccent(0xFFC23A2E.toInt(), clearBg, true)

    private fun dp(v: Int) = PlentyUi.dp(this, v)

    // ---------------------------------------------------------------- the screen

    private var bar: LinearLayout? = null
    private var body: LinearLayout? = null

    private fun build() {
        fit = -1
        secondKeys.clear()
        angleKey = null
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(page)
        }
        val top = topBar()
        bar = top
        root.addView(top, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val content = LinearLayout(this).apply {
            orientation = if (landscape && mode.calculator) LinearLayout.HORIZONTAL else LinearLayout.VERTICAL
        }
        body = content
        root.addView(content, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))
        val pad = dp(if (landscape) 12 else 16)
        val topGap = dp(if (landscape) 8 else 14)
        // Start with a safe guess (status bar + nav bar) so nothing sits under the bars,
        // then swap in the real insets once the window hands them over.
        fun sysBar(name: String): Int {
            val id = resources.getIdentifier(name, "dimen", "android")
            return if (id > 0) resources.getDimensionPixelSize(id) else dp(24)
        }
        top.setPadding(dp(16), sysBar("status_bar_height") + dp(4), dp(6), top.paddingBottom)
        content.setPadding(pad, topGap, pad, sysBar("navigation_bar_height") + pad)
        ViewCompat.setOnApplyWindowInsetsListener(root) { _, insets ->
            val b = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
            top.setPadding(b.left + dp(16), b.top + dp(4), b.right + dp(6), top.paddingBottom)
            // the keyboard (in the tools' boxes) pushes the content up rather than covering it
            val ime = insets.getInsets(WindowInsetsCompat.Type.ime()).bottom
            content.setPadding(b.left + pad, topGap, b.right + pad, maxOf(b.bottom, ime) + pad)
            insets
        }
        when {
            mode.calculator -> if (landscape) buildLandscape(content) else buildPortrait(content)
            mode == Mode.CONVERTER -> content.addView(converter.view(), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
            else -> content.addView(ToolScreens(this, ui).view(mode), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
        }
        setContentView(root)
        ViewCompat.requestApplyInsets(root)
        if (mode.calculator) {
            relabel()
            refresh()
        }
    }

    // ---------------------------------------------------------------- the top bar and its menu

    /** The app-coloured bar: what's showing (tap for the menu), then History and Settings. */
    private fun topBar(): LinearLayout {
        val barColour = PlentyTheme.shownBarColor(this)
        val on = PlentyTheme.onColor(barColour)
        val row = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            background = PlentyUi.rounded(this@MainActivity, barColour, 28, top = false)
            minimumHeight = dp(if (landscape) 48 else 56)
            setPadding(dp(16), 0, dp(6), dp(if (landscape) 4 else 12))
        }
        val picker = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(8), dp(6), dp(10), dp(6))
            minimumHeight = dp(48)
            background = ripple(barColour, 18)
            isClickable = true
            isFocusable = true
            contentDescription = getString(R.string.calc_mode_now, getString(mode.label))
            setOnClickListener { tap(it); modeMenu() }
        }
        ui.button(picker)
        picker.addView(ImageView(this).apply {
            setImageResource(mode.icon)
            imageTintList = ColorStateList.valueOf(on)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(24), dp(24)).apply { marginEnd = dp(10) })
        picker.addView(TextView(this).apply {
            text = getString(mode.label)
            textSize = if (landscape) 19f else 22f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(on)
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            ViewCompat.setAccessibilityHeading(this, true)
        }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { weight = 0f })
        picker.addView(ImageView(this).apply {
            setImageResource(R.drawable.calc_ic_down)
            imageTintList = ColorStateList.valueOf(on)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, LinearLayout.LayoutParams(dp(22), dp(22)).apply { marginStart = dp(4) })
        // the picker only as wide as its words (so it's clear what to tap), the rest of the bar empty
        row.addView(picker, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = -dp(8) })
        row.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        if (mode.calculator) row.addView(ui.icon(R.drawable.calc_ic_history, getString(R.string.calc_history), barColour, on) { tap(it); showHistory() })
        row.addView(ui.icon(org.fossify.commons.R.drawable.ic_settings_cog_vector, getString(R.string.calc_settings), barColour, on) {
            tap(it)
            startActivity(Intent(this, CalcSettingsActivity::class.java))
        })
        return row
    }

    /** The menu of modes: Calculator (Basic, Scientific), Converter, then the tools. In the middle of the screen. */
    private fun modeMenu() {
        val list = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(4), dp(16), dp(8))
        }
        var dialog: androidx.appcompat.app.AlertDialog? = null
        var lastSection = -1
        val headings = mapOf(Mode.BASIC.section to R.string.calc_menu_calculator, Mode.CONVERTER.section to R.string.calc_menu_convert, Mode.GST.section to R.string.calc_menu_tools)
        for (m in Mode.entries) {
            if (m.section != lastSection) {
                lastSection = m.section
                list.addView(ui.heading(getString(headings[m.section]!!)).apply { setPadding(dp(8), dp(if (list.childCount == 0) 4 else 14), dp(8), dp(6)) })
            }
            val on = m == mode
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding(dp(8), dp(6), dp(12), dp(6))
                minimumHeight = dp(52)
                background = ripple(if (on) opBg else card, 16)
                isClickable = true
                isFocusable = true
                contentDescription = getString(m.label)
                isSelected = on
                setOnClickListener {
                    dialog?.dismiss()
                    switchTo(m)
                }
            }
            ui.button(row)
            row.addView(ImageView(this).apply {
                setImageResource(m.icon)
                imageTintList = ColorStateList.valueOf(opText)
                scaleType = ImageView.ScaleType.CENTER
                background = PlentyUi.rounded(this@MainActivity, if (on) card else opBg, 12)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(dp(40), dp(40)).apply { marginEnd = dp(14) })
            row.addView(ui.words(getString(m.label), 16f, text, bold = on), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
            if (on) row.addView(ImageView(this).apply {
                setImageResource(org.fossify.commons.R.drawable.ic_check_vector)
                imageTintList = ColorStateList.valueOf(opText)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }, LinearLayout.LayoutParams(dp(22), dp(22)))
            list.addView(row, ui.full(2))
        }
        dialog = androidx.appcompat.app.AlertDialog.Builder(this)
            .setTitle(R.string.calc_menu_title)
            .setView(ScrollView(this).apply { addView(list) })
            .setNegativeButton(org.fossify.commons.R.string.cancel, null)
            .showPlenty(this)
    }

    /** Shows [m]. The sum on the calculator stays as it was. */
    fun switchTo(m: Mode) {
        if (m == mode) return
        mode = m
        prefs.mode = m
        if (m.calculator) prefs.setField(LAST_CALC, m.id)
        build()
        window.decorView.announceForAccessibility(getString(m.label))
    }

    /** [v] from the converter or a tool, as a new sum on the calculator (Basic or Scientific, whichever was last). */
    fun useInCalculator(v: Double) {
        keys.clear()
        keys.addAll(Calc.keysFor(v))
        shownAnswer = false
        problem = null
        prefs.keys = keys
        switchTo(Mode.of(prefs.field(LAST_CALC, Mode.BASIC.id))?.takeIf { it.calculator } ?: Mode.BASIC)
    }

    private fun buildPortrait(root: LinearLayout) {
        root.addView(display(), LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))

        if (mode == Mode.SCIENTIFIC) {
            // a short phone gets slightly shorter scientific keys, so the sum above them still has room
            val short = resources.configuration.screenHeightDp < 700
            val sci = grid(5, sciKeysPortrait(), keyHeight = if (short) 38 else 44, gap = if (short) 6 else 8, sci = true)
            root.addView(sci, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(14) })
        }

        val pad = keypad(rowWeight = true, gap = 12)
        root.addView(pad, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1.45f).apply { topMargin = dp(14) })
    }

    private fun buildLandscape(root: LinearLayout) {
        root.addView(display(), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 0.82f))
        val sci = grid(5, sciKeysLandscape(), keyHeight = 0, gap = 8, sci = true, fill = true)
        root.addView(sci, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1.05f).apply { marginStart = dp(12) })
        root.addView(keypad(rowWeight = true, gap = 8), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.MATCH_PARENT, 1f).apply { marginStart = dp(12) })
    }

    private fun display(): View {
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.BOTTOM or Gravity.END
            setPadding(dp(22), dp(18), dp(22), dp(20))
            background = PlentyUi.rounded(this@MainActivity, card, 28, stroke = if (hc || PlentyTheme.isSimple(this@MainActivity)) muted else 0)
        }
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        angleChip = TextView(this).apply {
            textSize = 12f
            setTypeface(typeface, Typeface.BOLD)
            setPadding(dp(10), dp(4), dp(10), dp(4))
            background = PlentyUi.rounded(this@MainActivity, opBg, 10)
            setTextColor(opText)
        }
        displayHead = head
        head.addView(angleChip)
        memoryChip = TextView(this).apply {
            text = "M"
            textSize = 12f
            setTypeface(typeface, Typeface.BOLD)
            setPadding(dp(10), dp(4), dp(10), dp(4))
            background = PlentyUi.rounded(this@MainActivity, opBg, 10)
            setTextColor(opText)
        }
        head.addView(memoryChip, LinearLayout.LayoutParams(ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { marginStart = dp(6) })
        head.addView(View(this), LinearLayout.LayoutParams(0, 1, 1f))
        box.addView(head, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        box.addView(View(this), LinearLayout.LayoutParams(1, 0, 1f))
        earlierLine = TextView(this).apply {
            textSize = 14f
            setTextColor(muted)
            gravity = Gravity.END
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.START
        }
        box.addView(earlierLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        exprLine = TextView(this).apply {
            gravity = Gravity.END
            maxLines = 3
            ellipsize = TextUtils.TruncateAt.START
        }
        box.addView(exprLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(4) })
        resultLine = TextView(this).apply {
            gravity = Gravity.END
            maxLines = 1
            includeFontPadding = false
        }
        box.addView(resultLine, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, dp(if (landscape) 56 else 76)).apply { topMargin = dp(6) })
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(resultLine, 20, if (landscape) 44 else 64, 2, TypedValue.COMPLEX_UNIT_SP)
        // hold for Copy (the answer) and Paste (a number or a sum copied from anywhere)
        box.setOnLongClickListener { v ->
            tap(v)
            copyOrPaste(v)
            true
        }
        box.contentDescription = getString(R.string.calc_display)
        displayBox = box
        // a short screen (a small phone with the scientific keys open, large text): the display goes compact rather
        // than cutting the sum off at the top
        box.addOnLayoutChangeListener { v, _, top, _, bottom, _, oldTop, _, oldBottom ->
            if (bottom - top == oldBottom - oldTop && fit >= 0) return@addOnLayoutChangeListener
            val scale = resources.configuration.fontScale.coerceAtLeast(1f)
            val heightDp = (bottom - top) / resources.displayMetrics.density / scale
            val f = when {
                heightDp < 150 -> 2
                heightDp < 215 -> 1
                else -> 0
            }
            if (f != fit) {
                fit = f
                v.post { applyFit(); refresh() }
            }
        }
        return box
    }

    private fun applyFit() {
        val f = fit.coerceAtLeast(0)
        displayBox.setPadding(dp(22), dp(if (f > 0) 12 else 18), dp(22), dp(if (f > 0) 12 else 20))
        exprLine.maxLines = 3 - f
        val height = when (f) {
            0 -> if (landscape) 56 else 76
            1 -> 56
            else -> 44
        }
        val biggest = when (f) {
            0 -> if (landscape) 44 else 64
            1 -> 44
            else -> 34
        }
        resultLine.layoutParams = resultLine.layoutParams.apply { this.height = dp(height) }
        TextViewCompat.setAutoSizeTextTypeUniformWithConfiguration(resultLine, 16, biggest, 2, TypedValue.COMPLEX_UNIT_SP)
    }

    // ---------------------------------------------------------------- keys

    private enum class Kind { NUM, OP, CLEAR, EQ, SCI }

    private class Key(val label: String, val kind: Kind, val spoken: String? = null, val icon: Int = 0, val second: Pair<String, String>? = null, val angle: Boolean = false, val long: (() -> Unit)? = null, val press: () -> Unit)

    private fun keypad(rowWeight: Boolean, gap: Int): View {
        val k = listOf(
            Key("AC", Kind.CLEAR, getString(R.string.calc_clear)) { clearAll() },
            Key("( )", Kind.OP, getString(R.string.calc_brackets)) { bracket() },
            Key("%", Kind.OP, getString(R.string.calc_percent)) { postfix(Calc.PCT) },
            Key(Calc.DIV, Kind.OP, getString(R.string.calc_divide)) { operator(Calc.DIV) },
            num("7"), num("8"), num("9"),
            Key(Calc.MUL, Kind.OP, getString(R.string.calc_times)) { operator(Calc.MUL) },
            num("4"), num("5"), num("6"),
            Key(Calc.SUB, Kind.OP, getString(R.string.calc_minus)) { operator(Calc.SUB) },
            num("1"), num("2"), num("3"),
            Key(Calc.ADD, Kind.OP, getString(R.string.calc_plus)) { operator(Calc.ADD) },
            num("0"),
            Key(".", Kind.NUM, getString(R.string.calc_point)) { point() },
            Key("", Kind.NUM, getString(R.string.calc_delete), icon = R.drawable.calc_ic_backspace, long = { clearAll() }) { backspace() },
            Key("=", Kind.EQ, getString(R.string.calc_equals)) { equals() },
        )
        return grid(4, k, keyHeight = 0, gap = gap, sci = false, fill = rowWeight)
    }

    private fun num(d: String) = Key(d, Kind.NUM) { digit(d) }

    private fun sciKeysPortrait() = listOf(
        Key("2nd", Kind.SCI, getString(R.string.calc_second)) { second = !second; relabel() },
        Key(if (prefs.degrees) "Deg" else "Rad", Kind.SCI, getString(R.string.calc_angles), angle = true) {
            prefs.degrees = !prefs.degrees
            relabel()
            refresh()
        },
        fn("sin(", "sin⁻¹("), fn("cos(", "cos⁻¹("), fn("tan(", "tan⁻¹("),
        Key("xʸ", Kind.SCI, getString(R.string.calc_power)) { operator(Calc.POW) },
        fn("log(", "10ˣ"), fn("ln(", "eˣ"),
        Key("(", Kind.SCI) { add(Calc.OPEN) },
        Key(")", Kind.SCI) { add(Calc.CLOSE) },
        fn("√(", "abs("),
        Key("x²", Kind.SCI, getString(R.string.calc_squared)) { postfix(Calc.SQUARE) },
        Key("π", Kind.SCI, getString(R.string.calc_pi)) { constant(Calc.PI_KEY) },
        Key("e", Kind.SCI, getString(R.string.calc_e)) { constant(Calc.E_KEY) },
        Key("!", Kind.SCI, getString(R.string.calc_factorial)) { postfix(Calc.FACT) },
    ) + memoryKeys()

    /** Sideways: the same keys and more, 2nd turning sin into sin⁻¹, ln into eˣ and log into 10ˣ. */
    private fun sciKeysLandscape(): List<Key> {
        val k = sciKeysPortrait().take(15)
        return k + listOf(
            Key("1/x", Kind.SCI, getString(R.string.calc_inverse)) { postfix(Calc.INVERSE) },
            Key("|x|", Kind.SCI, getString(R.string.calc_abs)) { function("abs(") },
            Key("EE", Kind.SCI, getString(R.string.calc_ee)) { exponent() },
            Key("Ans", Kind.SCI, getString(R.string.calc_ans)) { constant(Calc.ANS) },
            Key("Rand", Kind.SCI, getString(R.string.calc_random)) { constant(Calc.RAND) },
        ) + memoryKeys()
    }

    /** MC, MR, M+, M− and the fraction key. */
    private fun memoryKeys() = listOf(
        Key("MC", Kind.SCI, getString(R.string.calc_mc)) { memoryClear() },
        Key("MR", Kind.SCI, getString(R.string.calc_mr)) { memoryRecall() },
        Key("M+", Kind.SCI, getString(R.string.calc_m_plus)) { memoryAdd(1) },
        Key("M−", Kind.SCI, getString(R.string.calc_m_minus)) { memoryAdd(-1) },
        Key("a/b", Kind.SCI, getString(R.string.calc_fraction_key)) { toggleFractions() },
    )

    /** A function key, and what it becomes with 2nd on. */
    private fun fn(main: String, other: String): Key {
        val label = main.removeSuffix("(")
        val otherLabel = other.removeSuffix("(")
        return Key(label, Kind.SCI, second = label to otherLabel) {
            val k = if (second) other else main
            when (k) {
                "10ˣ" -> tenTo()
                "eˣ" -> function("exp(")
                "x²" -> postfix(Calc.SQUARE)
                else -> function(k)
            }
            if (second) { second = false; relabel() }
        }
    }

    private fun grid(columns: Int, list: List<Key>, keyHeight: Int, gap: Int, sci: Boolean, fill: Boolean = false): View {
        val col = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        list.chunked(columns).forEachIndexed { r, rowKeys ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL }
            rowKeys.forEachIndexed { c, key ->
                row.addView(keyView(key, sci), LinearLayout.LayoutParams(0, if (fill) ViewGroup.LayoutParams.MATCH_PARENT else dp(keyHeight), 1f).apply {
                    if (c > 0) marginStart = dp(gap)
                })
            }
            col.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, if (fill) 0 else ViewGroup.LayoutParams.WRAP_CONTENT, if (fill) 1f else 0f).apply {
                if (r > 0) topMargin = dp(gap)
            })
        }
        return col
    }

    private fun keyView(key: Key, sci: Boolean): View {
        val (bg, fg) = when (key.kind) {
            Kind.NUM -> card to text
            Kind.OP -> opBg to opText
            Kind.CLEAR -> clearBg to clearText
            Kind.EQ -> accent to PlentyTheme.onColor(accent)
            Kind.SCI -> sciBg to PlentyTheme.readableAccent(accent, sciBg, true)
        }
        val radius = if (sci) 16 else 24
        val v: View = if (key.icon != 0) {
            ImageView(this).apply {
                setImageResource(key.icon)
                imageTintList = ColorStateList.valueOf(fg)
                scaleType = ImageView.ScaleType.CENTER
            }
        } else {
            TextView(this).apply {
                text = key.label
                gravity = Gravity.CENTER
                setTextColor(fg)
                includeFontPadding = false
                maxLines = 1
                textSize = when {
                    sci -> if (key.label.length > 3) 14f else 16f
                    key.kind == Kind.NUM -> 28f
                    key.label.length > 1 -> 21f
                    else -> 27f
                }
                if (key.kind != Kind.NUM || sci) setTypeface(typeface, Typeface.BOLD)
                key.second?.let { secondKeys.add(this to it) }
                if (key.angle) angleKey = this
            }
        }
        v.background = ripple(bg, radius)
        if (PlentyTheme.isSimple(this) || hc) v.background = ripple(bg, radius, stroke = muted)
        v.isClickable = true
        v.isFocusable = true
        v.contentDescription = key.spoken ?: key.label
        ViewCompat.setAccessibilityDelegate(v, object : androidx.core.view.AccessibilityDelegateCompat() {
            override fun onInitializeAccessibilityNodeInfo(host: View, info: androidx.core.view.accessibility.AccessibilityNodeInfoCompat) {
                super.onInitializeAccessibilityNodeInfo(host, info)
                info.className = "android.widget.Button"
            }
        })
        v.setOnClickListener {
            tap(it)
            problem = null
            key.press()
            refresh()
        }
        key.long?.let { l -> v.setOnLongClickListener { tap(it); l(); refresh(); true } }
        return v
    }

    private fun ripple(color: Int, radius: Int, stroke: Int = 0): RippleDrawable {
        val r = PlentyTheme.mix(color, if (PlentyTheme.luminance(color) > 0.5) Color.BLACK else Color.WHITE, 0.18f)
        return RippleDrawable(ColorStateList.valueOf(r), PlentyUi.rounded(this, color, radius, stroke = stroke), null)
    }

    private fun relabel() {
        secondKeys.forEach { (v, labels) -> v.text = if (second) labels.second else labels.first }
        angleKey?.text = if (prefs.degrees) "Deg" else "Rad"
    }

    private fun tap(v: View) {
        if (prefs.vibrate) v.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
    }

    // ---------------------------------------------------------------- what the keys do

    /** After an answer: a digit starts a new sum; an operator carries on from the answer. */
    private fun startFresh(fromAnswer: Boolean) {
        if (!shownAnswer) return
        keys.clear()
        if (fromAnswer) keys.addAll(Calc.keysFor(answer))
        shownAnswer = false
    }

    /** Room for [n] more keys (a sum stops at [Calc.MAX_KEYS]). */
    private fun room(n: Int = 1) = keys.size + n <= Calc.MAX_KEYS

    private fun add(k: String) {
        startFresh(fromAnswer = k == Calc.CLOSE)
        if (room()) keys.add(k)
    }

    private fun digit(d: String) {
        startFresh(false)
        // 0 then 5 is 5, not 05
        if (currentNumber() == "0" && keys.lastOrNull() == "0") keys.removeAt(keys.size - 1)
        if (room()) keys.add(d)
    }

    private fun point() {
        startFresh(false)
        if (currentNumber().contains('.') || currentNumber().contains('E') || !room(2)) return
        if (currentNumber().isEmpty()) keys.add("0")
        keys.add(".")
    }

    private fun exponent() {
        startFresh(true)
        val n = currentNumber()
        if (n.isEmpty() || n.contains('E') || !room()) return
        keys.add(Calc.EXP)
    }

    /** The digits being typed (back to the last operator). */
    private fun currentNumber(): String {
        val sb = StringBuilder()
        for (k in keys.asReversed()) {
            if (k.length == 1 && (k[0].isDigit() || k == ".")) sb.insert(0, k)
            else if (k == Calc.EXP) sb.insert(0, 'E')
            else if (k == Calc.SUB && sb.startsWith("E").not() && keys.getOrNull(keys.size - sb.length - 2) == Calc.EXP) sb.insert(0, k)
            else break
        }
        return sb.toString()
    }

    private fun operator(op: String) {
        startFresh(true)
        if (!room(2)) return
        val last = keys.lastOrNull()
        when {
            last == null -> {
                if (op == Calc.SUB) keys.add(op) else { keys.addAll(Calc.keysFor(answer.takeIf { it != 0.0 } ?: 0.0)); keys.add(op) }
            }
            last in Calc.OPERATORS -> {
                // × then − is "times minus" (a negative number); otherwise the new operator replaces the old one
                if (op == Calc.SUB && last != Calc.SUB && last != Calc.ADD) keys.add(op)
                else {
                    keys.removeAt(keys.size - 1)
                    if (keys.lastOrNull() in Calc.OPERATORS) keys.removeAt(keys.size - 1)
                    if (keys.isNotEmpty() || op == Calc.SUB) keys.add(op)
                }
            }
            last.endsWith("(") || last == Calc.EXP -> if (op == Calc.SUB) keys.add(op)
            last == "." -> { keys.add("0"); keys.add(op) }
            else -> keys.add(op)
        }
    }

    private fun postfix(p: String) {
        startFresh(true)
        val last = keys.lastOrNull() ?: return
        if (last in Calc.OPERATORS || last.endsWith("(") || last == Calc.EXP || !room()) return
        keys.add(p)
    }

    private fun function(f: String) {
        startFresh(false)
        if (room()) keys.add(f)
    }

    private fun tenTo() {
        startFresh(false)
        if (room(4)) keys.addAll(listOf("1", "0", Calc.POW, Calc.OPEN))
    }

    private fun constant(c: String) {
        startFresh(false)
        if (room()) keys.add(c)
    }

    private fun bracket() {
        startFresh(true)
        val open = keys.count { it.endsWith("(") }
        val close = keys.count { it == Calc.CLOSE }
        val last = keys.lastOrNull()
        val endsValue = last != null && last !in Calc.OPERATORS && !last.endsWith("(") && last != Calc.EXP
        if (room()) keys.add(if (open > close && endsValue) Calc.CLOSE else Calc.OPEN)
    }

    private fun backspace() {
        if (shownAnswer) {
            clearAll()
            return
        }
        if (keys.isNotEmpty()) keys.removeAt(keys.size - 1)
    }

    private fun clearAll() {
        keys.clear()
        shownAnswer = false
        doneSum = ""
        problem = null
    }

    // ---------------------------------------------------------------- memory and fractions

    /** The number on screen: the answer, or what the sum so far works out to. Null if it doesn't work out. */
    private fun currentValue(): Double? = when {
        shownAnswer -> answer
        keys.isEmpty() -> null
        else -> try {
            Calc.evaluate(keys, prefs.degrees, answer)
        } catch (_: Exception) {
            null
        }
    }

    private fun memoryAdd(sign: Int) {
        val v = currentValue() ?: run {
            toast(R.string.calc_memory_nothing)
            return
        }
        val now = if (prefs.hasMemory) prefs.memory else 0.0
        val m = Calc.plus(now, sign * v)
        if (m.isInfinite() || m.isNaN()) return toast(R.string.calc_too_big)
        prefs.memory = m
        announce(getString(R.string.calc_memory_now, ui.show(m)))
    }

    private fun memoryRecall() {
        if (!prefs.hasMemory) {
            toast(R.string.calc_memory_empty)
            return
        }
        useAnswer(prefs.memory)
    }

    private fun memoryClear() {
        prefs.memory = Double.NaN
        announce(getString(R.string.calc_memory_cleared))
    }

    private fun toggleFractions() {
        prefs.fractions = !prefs.fractions
        toast(if (prefs.fractions) R.string.calc_fractions_on else R.string.calc_fractions_off)
    }

    private fun equals() {
        if (shownAnswer || keys.isEmpty()) return
        try {
            val v = Calc.evaluate(keys, prefs.degrees, answer)
            val sum = Calc.show(keys, prefs.grouping)
            CalcHistory.add(this, CalcHistory.Entry(sum, ArrayList(keys), v, System.currentTimeMillis()))
            answer = v
            doneSum = sum
            shownAnswer = true
            keys.clear()
            keys.addAll(Calc.keysFor(v))
            announce(ui.show(v))
        } catch (e: Calc.Problem) {
            problem = whyText(e.why)
            announce(problem!!)
        }
    }

    private fun whyText(why: Calc.Why) = getString(when (why) {
        Calc.Why.DIVIDE_BY_ZERO -> R.string.calc_divide_by_zero
        Calc.Why.NOT_A_NUMBER -> R.string.calc_not_a_number
        Calc.Why.TOO_BIG -> R.string.calc_too_big
        Calc.Why.INCOMPLETE -> R.string.calc_incomplete
    })

    private fun announce(s: String) {
        resultLine.announceForAccessibility(s)
    }

    // ---------------------------------------------------------------- showing it

    private fun currentNumberText(): String = if (shownAnswer) Calc.format(answer, prefs.placesOrNull, false).replace("−", "-") else
        try {
            Calc.format(Calc.evaluate(keys, prefs.degrees, answer), prefs.placesOrNull, false).replace("−", "-")
        } catch (_: Exception) {
            ""
        }

    private fun refresh() {
        angleChip.text = if (prefs.degrees) "DEG" else "RAD"
        angleChip.contentDescription = getString(if (prefs.degrees) R.string.calc_in_degrees else R.string.calc_in_radians)
        angleChip.visibility = if (landscape || mode == Mode.SCIENTIFIC || keys.any { it.endsWith("(") && it.length > 1 }) View.VISIBLE else View.GONE
        memoryChip.visibility = if (prefs.hasMemory) View.VISIBLE else View.GONE
        // very tight (a small phone in Scientific): the DEG chip goes, but the M stays while memory holds something
        if (fit == 2 && !landscape) angleChip.visibility = View.GONE
        displayHead?.visibility = if (fit == 2 && !landscape && !prefs.hasMemory) View.GONE else View.VISIBLE
        memoryChip.contentDescription = if (prefs.hasMemory) getString(R.string.calc_memory_now, ui.show(prefs.memory)) else null
        val last = CalcHistory.all(this).firstOrNull()
        earlierLine.text = if (!shownAnswer && last != null) getString(R.string.calc_earlier, last.sum, ui.show(last.answer)) else ""
        earlierLine.visibility = if (earlierLine.text.isNullOrEmpty() || fit > 0) View.GONE else View.VISIBLE
        // the biggest the sum's text can be: smaller when the display is short
        val cap = when (fit) {
            1 -> 26f
            2 -> 22f
            else -> 32f
        }
        val grouping = prefs.grouping
        when {
            shownAnswer -> {
                exprLine.text = "$doneSum ="
                exprLine.setTextColor(muted)
                exprLine.textSize = minOf(22f, cap)
                resultLine.text = ui.show(answer)
                resultLine.setTextColor(text)
                resultLine.setTypeface(Typeface.DEFAULT, Typeface.NORMAL)
            }
            problem != null -> {
                exprLine.text = Calc.show(keys, grouping)
                exprLine.setTextColor(text)
                exprLine.textSize = minOf(28f, cap)
                resultLine.text = problem
                resultLine.setTextColor(clearText)
            }
            else -> {
                exprLine.text = Calc.show(keys, grouping).ifEmpty { "0" }
                exprLine.setTextColor(if (keys.isEmpty()) muted else text)
                exprLine.textSize = minOf(if (keys.size > 24) 24f else 32f, cap)
                val preview = if (Calc.looksFinished(keys)) try {
                    "= " + ui.show(Calc.evaluate(keys, prefs.degrees, answer))
                } catch (_: Calc.Problem) {
                    ""
                } else ""
                resultLine.text = preview
                resultLine.setTextColor(muted)
            }
        }
        exprLine.contentDescription = exprLine.text.toString().replace("−", getString(R.string.calc_minus)).replace("×", getString(R.string.calc_times)).replace("÷", getString(R.string.calc_divide))
    }

    /** Hold the display: Copy the answer, or Paste a number or sum copied from anywhere. */
    private fun copyOrPaste(anchor: View) {
        val answerText = if (shownAnswer || problem == null) currentNumberText() else ""
        val menu = android.widget.PopupMenu(this, anchor, Gravity.END)
        menu.menu.add(0, 1, 0, getString(R.string.calc_copy)).isEnabled = answerText.isNotEmpty()
        menu.menu.add(0, 2, 1, getString(R.string.calc_paste)).isEnabled = clipboard()?.hasPrimaryClip() == true
        val value = currentValue()
        menu.menu.add(0, 3, 2, getString(R.string.calc_convert_this)).isEnabled = value != null && problem == null
        menu.menu.add(0, 4, 3, getString(if (prefs.fractions) R.string.calc_show_decimals else R.string.calc_show_fractions))
        menu.setOnMenuItemClickListener {
            when (it.itemId) {
                1 -> copy(answerText)
                2 -> paste()
                3 -> value?.let { v -> converter.start(v); switchTo(Mode.CONVERTER) }
                4 -> { toggleFractions(); refresh() }
            }
            true
        }
        menu.show()
    }

    private fun clipboard() = getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager

    /**
     * Pastes what's copied: on its own it starts a new sum, after an operator or a bracket it goes on the end (so
     * "100 × " then Paste works out 100 times the pasted number). Anything that isn't a sum is turned away.
     */
    private fun paste() {
        val text = try {
            clipboard()?.primaryClip?.takeIf { it.itemCount > 0 }?.getItemAt(0)?.coerceToText(this)
        } catch (_: Exception) {
            null
        }
        when (val r = Calc.fromText(text)) {
            is Calc.Pasted.TooLong -> toast(R.string.calc_paste_too_long)
            is Calc.Pasted.NotASum -> toast(R.string.calc_paste_not_a_sum)
            is Calc.Pasted.Keys -> {
                val last = keys.lastOrNull()
                val carryOn = !shownAnswer && last != null && (last in Calc.OPERATORS || last.endsWith("(") || last == Calc.OPEN)
                if (!carryOn) {
                    keys.clear()
                    shownAnswer = false
                }
                if (!room(r.keys.size)) {
                    toast(R.string.calc_paste_too_long)
                    return
                }
                keys.addAll(r.keys)
                problem = null
                refresh()
            }
        }
    }

    private fun copy(s: String) {
        if (s.isEmpty()) return
        try {
            clipboard()?.setPrimaryClip(ClipData.newPlainText(getString(R.string.app_name), s))
        } catch (_: Exception) {
            return
        }
        toast(getString(R.string.calc_copied, s))
    }

    // ---------------------------------------------------------------- history

    /**
     * History, in a sheet from the bottom: a search box, pinned sums at the top, then the newest. Tap a sum to use
     * its answer; hold it for Use, Copy, Pin and Delete.
     */
    private fun showHistory() {
        val sheet = BottomSheetDialog(this)
        val box = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(20), dp(10), dp(20), dp(20))
            background = PlentyUi.rounded(this@MainActivity, page, 28, bottom = false)
        }
        box.addView(View(this).apply { background = PlentyUi.rounded(this@MainActivity, muted, 3) }, LinearLayout.LayoutParams(dp(40), dp(5)).apply { gravity = Gravity.CENTER_HORIZONTAL; bottomMargin = dp(12) })
        val head = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
        head.addView(PlentyUi.text(this, getString(R.string.calc_history), 1.3f, bold = true).apply { ViewCompat.setAccessibilityHeading(this, true) }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
        val clear = TextView(this).apply {
            text = getString(R.string.calc_clear_history)
            setTextColor(PlentyTheme.textAccent(this@MainActivity))
            setTypeface(typeface, Typeface.BOLD)
            minHeight = dp(44)
            gravity = Gravity.CENTER
            setPadding(dp(12), 0, dp(12), 0)
        }
        head.addView(clear)
        box.addView(head)
        val search = android.widget.EditText(this).apply {
            hint = getString(R.string.calc_history_search)
            contentDescription = hint
            setHintTextColor(ui.muted)
            setTextColor(ui.text)
            isSingleLine = true
            background = PlentyUi.rounded(this@MainActivity, ui.card, 24, stroke = ui.edge)
            setPadding(dp(16), 0, dp(16), 0)
            minHeight = dp(48)
            setCompoundDrawablesRelativeWithIntrinsicBounds(org.fossify.commons.R.drawable.ic_search_vector, 0, 0, 0)
            compoundDrawablePadding = dp(10)
            TextViewCompat.setCompoundDrawableTintList(this, ColorStateList.valueOf(muted))
        }
        box.addView(search, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
        val rows = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        box.addView(ScrollView(this).apply { addView(rows) }, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
        val tip = PlentyUi.text(this, getString(R.string.calc_history_tip), 0.8f, muted).apply { gravity = Gravity.CENTER; setPadding(0, dp(12), 0, 0) }
        box.addView(tip)
        val whenFmt = DateFormat.getDateTimeInstance(DateFormat.MEDIUM, DateFormat.SHORT)

        fun fill() {
            rows.removeAllViews()
            val all = CalcHistory.all(this)
            val q = search.text.toString().trim().lowercase()
            val list = CalcHistory.shown(all).filter { e -> q.isEmpty() || e.sum.lowercase().contains(q) || ui.show(e.answer).replace(",", "").contains(q.replace(",", "")) }
            clear.visibility = if (all.any { !it.pinned }) View.VISIBLE else View.GONE
            search.visibility = if (all.size > 3) View.VISIBLE else View.GONE
            tip.visibility = if (list.isEmpty()) View.GONE else View.VISIBLE
            if (list.isEmpty()) {
                rows.addView(PlentyUi.text(this, getString(if (all.isEmpty()) R.string.calc_history_empty else R.string.calc_history_none), 0.95f, muted).apply { setPadding(0, dp(24), 0, dp(32)); gravity = Gravity.CENTER })
                return
            }
            list.forEach { e ->
                val row = LinearLayout(this).apply {
                    orientation = LinearLayout.VERTICAL
                    gravity = Gravity.END
                    setPadding(dp(16), dp(12), dp(16), dp(12))
                    background = ripple(card, 18)
                    isClickable = true
                    setOnClickListener {
                        useAnswer(e.answer)
                        sheet.dismiss()
                    }
                }
                val top = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
                if (e.pinned) top.addView(ImageView(this).apply {
                    setImageResource(org.fossify.commons.R.drawable.ic_pin_filled_vector)
                    imageTintList = ColorStateList.valueOf(ui.textAccent)
                    importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
                }, LinearLayout.LayoutParams(dp(16), dp(16)).apply { marginEnd = dp(6) })
                top.addView(PlentyUi.text(this, whenFmt.format(Date(e.at)), 0.75f, muted), LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
                row.addView(top, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT))
                row.addView(PlentyUi.text(this, e.sum, 0.95f, muted).apply { gravity = Gravity.END })
                row.addView(PlentyUi.text(this, "= " + ui.show(e.answer), 1.25f, text, bold = true).apply { gravity = Gravity.END })
                row.contentDescription = getString(if (e.pinned) R.string.calc_history_row_pinned else R.string.calc_history_row, e.sum, ui.show(e.answer))
                row.setOnLongClickListener { v ->
                    tap(v)
                    val menu = android.widget.PopupMenu(this, v, Gravity.END)
                    menu.menu.add(0, 1, 0, getString(R.string.calc_use_answer))
                    menu.menu.add(0, 2, 1, getString(R.string.calc_copy))
                    menu.menu.add(0, 3, 2, getString(if (e.pinned) R.string.calc_unpin else R.string.calc_pin))
                    menu.menu.add(0, 4, 3, getString(R.string.calc_delete_sum))
                    menu.setOnMenuItemClickListener {
                        when (it.itemId) {
                            1 -> { useAnswer(e.answer); sheet.dismiss() }
                            2 -> copy(Calc.format(e.answer, prefs.placesOrNull, false).replace("−", "-"))
                            3 -> { CalcHistory.pin(this, e, !e.pinned); fill() }
                            4 -> { CalcHistory.delete(this, e); fill(); refresh() }
                        }
                        true
                    }
                    menu.show()
                    true
                }
                // the menu's actions for screen readers too
                ViewCompat.addAccessibilityAction(row, getString(if (e.pinned) R.string.calc_unpin else R.string.calc_pin)) { _, _ -> CalcHistory.pin(this, e, !e.pinned); fill(); true }
                ViewCompat.addAccessibilityAction(row, getString(R.string.calc_delete_sum)) { _, _ -> CalcHistory.delete(this, e); fill(); refresh(); true }
                rows.addView(row, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT).apply { topMargin = dp(8) })
            }
        }
        clear.setOnClickListener {
            PlentyDialogs.show(this@MainActivity, getString(R.string.calc_clear_history), getString(R.string.calc_clear_history_sure), getString(R.string.calc_clear), {
                CalcHistory.clear(this@MainActivity)
                fill()
                refresh()
            }, getString(android.R.string.cancel))
        }
        search.addTextChangedListener(object : android.text.TextWatcher {
            override fun beforeTextChanged(s: CharSequence?, start: Int, count: Int, after: Int) {}
            override fun onTextChanged(s: CharSequence?, start: Int, before: Int, count: Int) {}
            override fun afterTextChanged(s: android.text.Editable?) = fill()
        })
        fill()
        // the last line stays above the gesture bar or taskbar
        ViewCompat.setOnApplyWindowInsetsListener(box) { v, insets ->
            val bottom = maxOf(insets.getInsets(WindowInsetsCompat.Type.systemBars()).bottom, insets.getInsets(WindowInsetsCompat.Type.ime()).bottom)
            v.setPadding(v.paddingLeft, v.paddingTop, v.paddingRight, dp(20) + bottom)
            insets
        }
        sheet.setContentView(box)
        (box.parent as? View)?.setBackgroundColor(Color.TRANSPARENT)
        // open all the way (sideways or on a tablet it would only peek, under the taskbar), and not wider than a
        // phone on a big screen
        sheet.behavior.apply {
            skipCollapsed = true
            state = com.google.android.material.bottomsheet.BottomSheetBehavior.STATE_EXPANDED
            maxWidth = dp(640)
        }
        sheet.show()
    }

    /** A past answer goes into the sum: on its own, or after an operator. */
    private fun useAnswer(v: Double) {
        val last = keys.lastOrNull()
        if (shownAnswer || keys.isEmpty() || !(last in Calc.OPERATORS || last?.endsWith("(") == true)) {
            keys.clear()
            shownAnswer = false
        }
        val add = Calc.keysFor(v)
        if (room(add.size)) keys.addAll(add)
        problem = null
        refresh()
    }

    companion object {
        /** Basic or Scientific, whichever was used last: where "Use in calculator" goes. */
        private const val LAST_CALC = "last_calculator"
    }
}
