package org.plentysoftware.calculator

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import java.time.LocalDate

class ToolsTest {
    private fun conv(v: Double, g: Units.Group, from: String, to: String) = Units.convert(v, g.unit(from)!!, g.unit(to)!!)

    @Test fun everyGroupIsSound() {
        for (g in Units.GROUPS) {
            assertNotNull(g.id + " from", g.unit(g.from))
            assertNotNull(g.id + " to", g.unit(g.to))
            assertEquals(g.id + " ids unique", g.units.size, g.units.map { it.id }.distinct().size)
            // every unit there and back gives what it started with
            for (u in g.units) for (w in g.units) {
                val there = Units.convert(7.25, u, w)
                val back = Units.convert(there, w, u)
                assertEquals("${g.id} ${u.id}->${w.id}", 7.25, back, 1e-9)
            }
        }
        assertEquals(17, Units.GROUPS.size)
        assertEquals(Units.GROUPS.size, Units.GROUPS.map { it.id }.distinct().size)
    }

    @Test fun lengths() {
        assertEquals(2.54, conv(1.0, Units.LENGTH, "in", "cm"), 0.0)
        assertEquals(1.609344, conv(1.0, Units.LENGTH, "mi", "km"), 0.0)
        assertEquals(180.34, conv(71.0, Units.LENGTH, "in", "cm"), 0.0)
        assertEquals(3.28083989501312, conv(1.0, Units.LENGTH, "m", "ft"), 1e-12)
    }

    @Test fun weights() {
        assertEquals(2.20462262184878, conv(1.0, Units.WEIGHT, "kg", "lb"), 1e-12)
        assertEquals(14.0, conv(1.0, Units.WEIGHT, "st", "lb"), 1e-12)
        assertEquals(16.0, conv(1.0, Units.WEIGHT, "lb", "oz"), 1e-12)
    }

    @Test fun temperatures() {
        assertEquals(212.0, conv(100.0, Units.TEMPERATURE, "c", "f"), 1e-9)
        assertEquals(-40.0, conv(-40.0, Units.TEMPERATURE, "f", "c"), 1e-9)
        assertEquals(0.0, conv(-273.15, Units.TEMPERATURE, "c", "k"), 1e-9)
        assertEquals(37.0, conv(98.6, Units.TEMPERATURE, "f", "c"), 1e-9)
    }

    @Test fun volumesAndAreas() {
        assertEquals(12.5, conv(1.0, Units.VOLUME, "cup", "tbsp"), 1e-12)
        assertEquals(3.785411784, conv(1.0, Units.VOLUME, "gal_us", "l"), 1e-12)
        assertEquals(10000.0, conv(1.0, Units.AREA, "ha", "m2"), 0.0)
        assertEquals(27.8709120, conv(3.0, Units.AREA, "square", "m2"), 1e-9)
        assertEquals(2.47105381467165, conv(1.0, Units.AREA, "ha", "acre"), 1e-12)
    }

    @Test fun speedsTimeData() {
        assertEquals(100.0, conv(27.7777777777778, Units.SPEED, "mps", "kmh"), 1e-9)
        assertEquals(62.1371192237334, conv(100.0, Units.SPEED, "kmh", "mph"), 1e-9)
        assertEquals(90.0, conv(1.5, Units.TIME, "h", "min"), 0.0)
        assertEquals(1024.0, conv(1.0, Units.DATA, "mib", "kib"), 0.0)
        assertEquals(931.322574615479, conv(1.0, Units.DATA, "tb", "gib"), 1e-9)
        assertEquals(12.5, conv(100.0, Units.DATA_SPEED, "mbps", "MBps"), 1e-12)
    }

    @Test fun fuelUse() {
        assertEquals(23.5214583333333, conv(10.0, Units.FUEL, "l100", "mpg_us"), 1e-9)
        assertEquals(10.0, conv(10.0, Units.FUEL, "l100", "kml"), 1e-12)
        assertEquals(10.0, conv(23.5214583333333, Units.FUEL, "mpg_us", "l100"), 1e-9)
        assertTrue(conv(0.0, Units.FUEL, "kml", "l100").isNaN())
    }

    @Test fun powerEnergyPressureMore() {
        assertEquals(134.102208959503, conv(100.0, Units.POWER, "kw", "hp"), 1e-9)
        assertEquals(1.0, conv(4.184, Units.ENERGY, "kj", "kcal"), 1e-12)
        assertEquals(3.6, conv(1.0, Units.ENERGY, "kwh", "mj"), 1e-12)
        assertEquals(14.6959487755142, conv(1.0, Units.PRESSURE, "atm", "psi"), 1e-9)
        assertEquals(32.0, conv(220.0, Units.PRESSURE, "kpa", "psi"), 0.1)
        assertEquals(Math.PI, conv(180.0, Units.ANGLE, "deg", "rad"), 1e-12)
        assertEquals(9.80665, conv(1.0, Units.FORCE, "kgf", "n"), 1e-12)
        assertEquals(73.756214927727, conv(100.0, Units.TORQUE, "nm", "lbft"), 1e-9)
        assertEquals(50.0, conv(3000.0, Units.FREQUENCY, "rpm", "hz"), 1e-12)
    }

    @Test fun currency() {
        val g = Units.currency(mapOf("EUR" to 1.0, "AUD" to 1.65, "USD" to 1.1), { it }, "AUD", "USD")
        assertEquals(110.0, Units.convert(165.0, g.unit("AUD")!!, g.unit("USD")!!), 1e-9)
        assertEquals(listOf("AUD", "EUR", "USD"), g.units.map { it.id })
    }

    @Test fun rates() {
        val json = """[{"date":"2026-12-04","base":"EUR","quote":"EUR","rate":1.0},
            {"date":"2026-12-05","base":"EUR","quote":"AUD","rate":1.6512},
            {"date":"2026-12-05","base":"EUR","quote":"USD","rate":1.0834},
            {"date":"2026-12-05","base":"EUR","quote":"XAU","rate":0.0004},
            {"date":"2026-12-05","base":"EUR","quote":"BAD","rate":-1},
            {"date":"2026-12-05","base":"USD","quote":"JPY","rate":150},
            {"date":"2026-12-05","base":"EUR","quote":"lower","rate":2}]"""
        val p = Rates.parse(json)!!
        assertEquals(setOf("EUR", "AUD", "USD"), p.rates.keys)
        assertEquals(1.6512, p.rates["AUD"]!!, 0.0)
        assertEquals("2026-12-05", p.date)
        assertNull(Rates.parse("{\"status\":422,\"message\":\"invalid currency\"}"))
        assertNull(Rates.parse("not json"))
        assertNull(Rates.parse("[]"))
    }

    @Test fun gst() {
        val add = Tools.gst(100.0, 10.0, includes = false)
        assertEquals(10.0, add.gst, 0.0)
        assertEquals(110.0, add.including, 0.0)
        val inc = Tools.gst(110.0, 10.0, includes = true)
        assertEquals(100.0, inc.excluding, 1e-9)
        assertEquals(10.0, inc.gst, 1e-9)
        val fifteen = Tools.gst(115.0, 15.0, includes = true)
        assertEquals(15.0, fifteen.gst, 1e-9)
        assertEquals(0.0, Tools.gst(50.0, 0.0, false).gst, 0.0)
    }

    @Test fun percents() {
        assertEquals(12.0, Tools.percentOf(15.0, 80.0), 0.0)
        assertEquals(15.0, Tools.whatPercent(12.0, 80.0), 0.0)
        assertTrue(Tools.whatPercent(1.0, 0.0).isNaN())
        assertEquals(25.0, Tools.change(80.0, 100.0), 0.0)
        assertEquals(-20.0, Tools.change(100.0, 80.0), 0.0)
        assertEquals(50.0, Tools.change(-100.0, -50.0), 0.0)
        val d = Tools.discount(79.95, 30.0)
        assertEquals(55.965, d.pay, 1e-9)
        assertEquals(23.985, d.save, 1e-9)
        assertEquals(55.97, Tools.cents(d.pay), 0.0)
        assertEquals(0.13, Tools.cents(0.125), 0.0)
    }

    @Test fun tipAndSplit() {
        val s = Tools.split(100.0, 10.0, 3, roundUp = false)
        assertEquals(10.0, s.tip, 0.0)
        assertEquals(110.0, s.total, 0.0)
        assertEquals(36.6666666666667, s.each, 1e-9)
        val r = Tools.split(100.0, 10.0, 3, roundUp = true)
        assertEquals(37.0, r.each, 0.0)
        assertEquals(111.0, r.total, 0.0)
        assertEquals(11.0, r.tip, 1e-9)
        // already whole: stays put
        assertEquals(30.0, Tools.split(60.0, 0.0, 2, roundUp = true).each, 0.0)
        // 0 people counts as 1
        assertEquals(50.0, Tools.split(50.0, 0.0, 0, false).each, 0.0)
    }

    @Test fun dates() {
        val b = Tools.between(LocalDate.of(2026, 12, 5), LocalDate.of(2027, 3, 1), includeEnd = false)
        assertEquals(86, b.days)
        assertEquals(12, b.weeks)
        assertEquals(2, b.weekDays)
        assertEquals(2, b.period.months)
        assertEquals(24, b.period.days)
        // Monday 7 Dec to Friday 11 Dec 2026, both counted: 5 days, all working days
        val week = Tools.between(LocalDate.of(2026, 12, 7), LocalDate.of(2026, 12, 11), includeEnd = true)
        assertEquals(5, week.days)
        assertEquals(5, week.workingDays)
        // backwards gives the same
        assertEquals(86, Tools.between(LocalDate.of(2027, 3, 1), LocalDate.of(2026, 12, 5), false).days)
        // two weeks has 10 working days, wherever it starts
        assertEquals(10, Tools.between(LocalDate.of(2026, 12, 5), LocalDate.of(2026, 12, 19), false).workingDays)
        assertEquals(LocalDate.of(2027, 3, 1), Tools.add(LocalDate.of(2026, 12, 5), 0, 2, 3, 3, back = false))
        assertEquals(LocalDate.of(2026, 2, 28), Tools.add(LocalDate.of(2026, 3, 31), 0, 1, 0, 0, back = true))
    }

    @Test fun loans() {
        val l = Tools.loan(500000.0, 6.0, 30.0, 12)!!
        assertEquals(2997.75, Tools.cents(l.repayment), 0.0)
        assertEquals(360, l.count)
        assertEquals(579190.95, Tools.cents(l.interest), 0.05)
        val free = Tools.loan(1200.0, 0.0, 1.0, 12)!!
        assertEquals(100.0, free.repayment, 0.0)
        assertEquals(0.0, free.interest, 0.0)
        assertNull(Tools.loan(0.0, 5.0, 1.0, 12))
        assertNull(Tools.loan(100.0, 5.0, 0.0, 12))
        val s = Tools.savings(1000.0, 100.0, 5.0, 10.0, 12)!!
        assertEquals(17175.24, Tools.cents(s.balance), 0.05)
        assertEquals(13000.0, s.deposited, 0.0)
        assertEquals(2400.0, Tools.savings(0.0, 100.0, 0.0, 2.0, 12)!!.balance, 0.0)
    }

    @Test fun unitPrices() {
        val a = Tools.perBase(4.50, 500.0, Tools.Measure.G)!!
        val b = Tools.perBase(8.00, 1.0, Tools.Measure.KG)!!
        assertEquals(0.9, Tools.perShown(a, Tools.Measure.G, big = false), 1e-12)
        assertEquals(8.0, Tools.perShown(b, Tools.Measure.KG, big = true), 1e-12)
        assertEquals(1, Tools.cheapest(listOf(a to 0, b to 0)))
        // grams against litres can't be compared
        assertNull(Tools.cheapest(listOf(a to 0, 0.001 to 1)))
        assertNull(Tools.perBase(3.0, 0.0, Tools.Measure.G))
        assertNull(Tools.cheapest(listOf(a to 0, null to 0)))
    }

    @Test fun trips() {
        val t = Tools.trip(350.0, 8.5, 1.899, both = true, people = 2, metric = true)!!
        assertEquals(59.5, t.fuel, 1e-9)
        assertEquals(112.9905, t.cost, 1e-9)
        assertEquals(56.49525, t.each, 1e-9)
        val us = Tools.trip(300.0, 30.0, 3.5, both = false, people = 1, metric = false)!!
        assertEquals(10.0, us.fuel, 1e-12)
        assertEquals(35.0, us.cost, 1e-12)
        assertNull(Tools.trip(100.0, 0.0, 2.0, false, 1, true))
    }

    @Test fun bases() {
        assertEquals(255L, Tools.parseBase("1111 1111", 2))
        assertEquals(255L, Tools.parseBase("ff", 16))
        assertEquals(255L, Tools.parseBase("0xFF", 16))
        assertEquals(8L, Tools.parseBase("10", 8))
        assertNull(Tools.parseBase("12", 2))
        assertNull(Tools.parseBase("", 10))
        assertNull(Tools.parseBase("99999999999999999999", 10))
        assertEquals("1111 1111", Tools.showBase(255, 2))
        assertEquals("FF", Tools.showBase(255, 16))
        assertEquals("1 0000", Tools.showBase(16, 2))
        assertEquals("1,000,000", Tools.showBase(1000000, 10))
        assertEquals("-A", Tools.showBase(-10, 16))
    }

    @Test fun fractions() {
        fun f(v: Double, mixed: Boolean = true) = Fractions.of(v)?.let { Fractions.show(it, mixed, true) }
        assertEquals("3/4", f(0.75))
        assertEquals("1 1/2", f(1.5))
        assertEquals("3/2", f(1.5, mixed = false))
        assertEquals("1/3", f(Calc.tidy(1.0 / 3)))
        assertEquals("−2 2/7", f(Calc.tidy(-16.0 / 7)))
        assertEquals("1,234 1/8", f(1234.125))
        assertNull(f(2.0))
        assertNull(f(Math.PI))
        assertNull(f(0.123456789))
    }
}

class WidgetSumTest {
    private fun press(w: WidgetSum, vararg k: String) = k.forEach { w.press(it) }

    @Test fun typesAndWorksOut() {
        val w = WidgetSum()
        press(w, "1", "2", "×", "3")
        assertEquals("12 × 3", w.main(true))
        assertEquals("= 36", w.top(true))
        assertTrue(w.press("="))
        assertEquals("36", w.main(true))
        assertEquals("12 × 3 =", w.top(true))
        // an operator carries on from the answer, a digit starts again
        press(w, "+", "4", "=")
        assertEquals("40", w.main(true))
        press(w, "7")
        assertEquals("7", w.main(true))
    }

    @Test fun operatorsAndBrackets() {
        val w = WidgetSum()
        press(w, "+")
        assertEquals("0 +", w.main(true))
        press(w, "×")
        assertEquals("0 ×", w.main(true))
        press(w, "−", "2")
        assertEquals("0 × −2", w.main(true))
        w.clear()
        press(w, "( )", "2", "+", "3", "( )", "×", "4", "=")
        assertEquals("20", w.main(true))
        w.clear()
        press(w, "2", "0", "0", "+", "1", "0", "%", "=")
        assertEquals("220", w.main(true))
        w.clear()
        press(w, "0", "0", "5")
        assertEquals("5", w.main(true))
        press(w, ".", ".", "5")
        assertEquals("5.5", w.main(true))
    }

    @Test fun problemsAndDelete() {
        val w = WidgetSum()
        press(w, "5", "÷", "0")
        assertTrue(!w.press("="))
        assertEquals(Calc.Why.DIVIDE_BY_ZERO, w.problem)
        press(w, "del")
        assertEquals("5 ÷", w.main(true))
        press(w, "ac")
        assertEquals("0", w.main(true))
        assertEquals("", w.top(true))
    }
}
