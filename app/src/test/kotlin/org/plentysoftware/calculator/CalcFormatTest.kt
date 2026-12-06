package org.plentysoftware.calculator

import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import java.util.Locale

class CalcFormatTest {
    @After fun back() = CalcFormat.set('.', ',')

    @Test fun australiaIsAsWritten() {
        CalcFormat.set('.', ',')
        assertEquals("1,284.5", CalcFormat.shown("1,284.5"))
        assertEquals("1,284.5", CalcFormat.toPlain("1,284.5"))
        assertEquals(1284.5, CalcUi.number("1,284.5")!!, 0.0)
    }

    @Test fun germanyShowsCommaDecimals() {
        CalcFormat.set(',', '.')
        assertEquals("1.284,5", CalcFormat.shown("1,284.5"))
        assertEquals("12 × 3,5", CalcFormat.shown("12 × 3.5"))
        assertEquals("1.234.567,25", CalcFormat.shown(Calc.format(1234567.25, null, true)))
    }

    @Test fun germanyReadsBothMarks() {
        CalcFormat.set(',', '.')
        assertEquals("1284.5", CalcFormat.toPlain("1.284,5"))
        assertEquals("12500000", CalcFormat.toPlain("12.500.000"))
        // a keyboard with only a point: still the decimal point
        assertEquals("1.5", CalcFormat.toPlain("1.5"))
        assertEquals("0.125", CalcFormat.toPlain("0.125"))
        assertEquals("3.14159", CalcFormat.toPlain("3.14159"))
        assertEquals(1284.5, CalcUi.number("1.284,5")!!, 0.0)
        assertEquals(2.5, CalcUi.number("2,5")!!, 0.0)
        assertEquals(1.5, CalcUi.number("1.5")!!, 0.0)
    }

    @Test fun pastedSumsInGermanMarks() {
        CalcFormat.set(',', '.')
        val keys = (Calc.fromText(CalcFormat.toPlain("1.284,50 + 2,5")) as Calc.Pasted.Keys).keys
        assertEquals(1287.0, Calc.evaluate(keys, true), 1e-9)
    }

    @Test fun franceAndSwitzerland() {
        CalcFormat.set(',', ' ')
        assertEquals("1 284,5", CalcFormat.shown("1,284.5"))
        assertEquals("1284.5", CalcFormat.toPlain("1 284,5"))
        CalcFormat.set('.', '’')
        assertEquals("1’284.5", CalcFormat.shown("1,284.5"))
        assertEquals("1284.5", CalcFormat.toPlain("1’284.5"))
    }

    @Test fun oddMarksFallBack() {
        CalcFormat.set('x', 'y')
        assertEquals('.', CalcFormat.decimal)
        assertEquals(',', CalcFormat.group)
        CalcFormat.set(',', ',')
        assertEquals(',', CalcFormat.decimal)
        assertEquals('.', CalcFormat.group)
    }

    @Test fun localeMarks() {
        assertEquals('.' to ',', CalcFormat.marks(Locale.US))
        val (d, g) = CalcFormat.marks(Locale.GERMANY)
        assertEquals(',', d)
        assertTrue(g != d)
    }

    @Test fun settingsDefaultsAreEveryChangeableSetting() {
        val keys = CalcPrefs.DEFAULTS.keys
        listOf("degrees", "places", "grouping", "vibrate", "keep_history", "start_in", "fractions", "mixed", "gst_rate", "fuel_cents", "currency")
            .forEach { assertTrue(it, it in keys) }
        // data isn't a setting: Reset all settings leaves it alone
        listOf("memory", "saved", "recent").forEach { assertTrue(it, it !in keys) }
    }
}
