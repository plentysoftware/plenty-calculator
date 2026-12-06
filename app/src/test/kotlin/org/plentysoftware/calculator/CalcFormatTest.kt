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

    @Test fun regionMarksAreKeptReadable() {
        // what PlentyRegion gives for Australia, Germany, France and Switzerland, as the calculator shows them
        assertEquals('.' to ',', CalcFormat.clean('.', ','))
        assertEquals(',' to '.', CalcFormat.clean(',', '.'))
        assertEquals(',' to '\u202F', CalcFormat.clean(',', '\u202F'))
        assertEquals('.' to '’', CalcFormat.clean('.', '’'))
        // a mark the calculator can't type (Arabic's decimal mark) or a clash falls back
        assertEquals('.' to ',', CalcFormat.clean('\u066B', '\u066C'))
        assertEquals(',' to '.', CalcFormat.clean(',', ','))
        assertEquals('.' to ',', CalcFormat.clean('.', '.'))
    }

    @Test fun thisPhonesStateIsNotASetting() {
        val local = CalcPrefs.PHONE_ONLY.toSet()
        listOf("mode", "keys", "ans", "scientific", "f_loan_kind", "f_up_count").forEach {
            assertTrue(it, org.plentysoftware.settings.PlentySettingsRules.isThisPhoneOnly(it, local))
        }
        // and every real setting still travels
        CalcPrefs.DEFAULTS.keys.forEach { assertTrue(it, !org.plentysoftware.settings.PlentySettingsRules.isThisPhoneOnly(it, local)) }
    }

    @Test fun plainHttpOnlyForTheWifiNeverForRates() {
        // Move to a new phone fetches from the other phone over plain http on the Wi-Fi: blocking it broke receiving
        val f = listOf("src/main/res/xml/network_security_config.xml", "app/src/main/res/xml/network_security_config.xml")
            .map { java.io.File(it) }.first { it.exists() }
        val doc = javax.xml.parsers.DocumentBuilderFactory.newInstance().newDocumentBuilder().parse(f)
        val base = doc.getElementsByTagName("base-config").item(0) as org.w3c.dom.Element
        assertEquals("true", base.getAttribute("cleartextTrafficPermitted"))
        val rates = doc.getElementsByTagName("domain-config").item(0) as org.w3c.dom.Element
        assertEquals("false", rates.getAttribute("cleartextTrafficPermitted"))
        val domains = (0 until rates.getElementsByTagName("domain").length).map { rates.getElementsByTagName("domain").item(it).textContent.trim() }
        assertTrue(java.net.URI(Rates.URL).host.let { h -> domains.any { h == it || h.endsWith(".$it") } })
        assertTrue(Rates.URL.startsWith("https://"))
        // no user-added certificates
        val certs = doc.getElementsByTagName("certificates")
        (0 until certs.length).forEach { assertEquals("system", (certs.item(it) as org.w3c.dom.Element).getAttribute("src")) }
    }

    @Test fun settingsDefaultsAreEveryChangeableSetting() {
        val keys = CalcPrefs.DEFAULTS.keys
        listOf("degrees", "places", "grouping", "vibrate", "keep_history", "start_in", "fractions", "mixed", "gst_rate", "fuel_cents", "currency")
            .forEach { assertTrue(it, it in keys) }
        // data isn't a setting: Reset all settings leaves it alone
        listOf("memory", "saved", "recent").forEach { assertTrue(it, it !in keys) }
    }
}
