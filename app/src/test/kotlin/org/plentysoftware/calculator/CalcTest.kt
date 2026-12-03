package org.plentysoftware.calculator

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

class CalcTest {
    /** "12+3" as keys: each character a key, except words in braces: "{sin(}30". */
    private fun keys(s: String): List<String> {
        val out = ArrayList<String>()
        var i = 0
        while (i < s.length) {
            if (s[i] == '{') {
                val end = s.indexOf('}', i)
                out.add(s.substring(i + 1, end))
                i = end + 1
            } else {
                out.add(s[i].toString())
                i++
            }
        }
        return out
    }

    private fun calc(s: String, degrees: Boolean = true, ans: Double = 0.0) = Calc.evaluate(keys(s), degrees, ans) { 0.5 }

    private fun problem(s: String, why: Calc.Why) {
        try {
            calc(s)
            fail("$s should not work out")
        } catch (e: Calc.Problem) {
            assertEquals(s, why, e.why)
        }
    }

    @Test fun basics() {
        assertEquals(15408.0, calc("1284×12"), 0.0)
        assertEquals(128.0, calc("640÷5"), 0.0)
        assertEquals(7.0, calc("1+2×3"), 0.0)
        assertEquals(9.0, calc("(1+2)×3"), 0.0)
        assertEquals(-3.0, calc("−3"), 0.0)
        assertEquals(5.0, calc("2−−3"), 0.0)
        assertEquals(0.3, calc("0.1+0.2"), 0.0)
        assertEquals(0.5, calc(".5"), 0.0)
    }

    @Test fun bracketsCloseThemselves() {
        assertEquals(3.0, calc("(1+2×(1+0"), 0.0)
        assertEquals(3.0, calc("(1+2"), 0.0)
    }

    @Test fun sideBySideMultiplies() {
        assertEquals(Math.PI * 2, calc("2{π}"), 1e-12)
        assertEquals(12.0, calc("3(4)"), 0.0)
        assertEquals(21.0, calc("(1+2)(3+4)"), 0.0)
        assertEquals(1.0, calc("2{sin(}30)"), 1e-12)
    }

    @Test fun percentages() {
        assertEquals(0.1, calc("10%"), 0.0)
        assertEquals(220.0, calc("200+10%"), 1e-9)
        assertEquals(180.0, calc("200−10%"), 1e-9)
        assertEquals(20.0, calc("200×10%"), 1e-9)
        assertEquals(9.6, calc("15%×64"), 1e-9)
    }

    @Test fun scientific() {
        assertEquals(0.5, calc("{sin(}30)"), 0.0)
        assertEquals(0.0, calc("{sin(}180)"), 0.0)
        assertEquals(4.5, calc("{sin(}30)+{√(}16)"), 0.0)
        assertEquals(30.0, calc("{sin⁻¹(}0.5)"), 1e-9)
        assertEquals(1.0, calc("{sin(}{π}÷2)", degrees = false), 1e-12)
        assertEquals(2.0, calc("{log(}100)"), 0.0)
        assertEquals(1.0, calc("{ln(}{e})"), 1e-12)
        assertEquals(1024.0, calc("2^10"), 0.0)
        assertEquals(512.0, calc("2^3^2"), 0.0)
        assertEquals(25.0, calc("5{²}"), 0.0)
        assertEquals(0.25, calc("4{⁻¹}"), 0.0)
        assertEquals(120.0, calc("5!"), 0.0)
        assertEquals(7.0, calc("{abs(}−7)"), 0.0)
        assertEquals(1000.0, calc("10^3"), 0.0)
        assertEquals(1.5e20, calc("1.5E20"), 0.0)
        assertEquals(2.5e-3, calc("2.5E−3"), 1e-18)
        assertEquals(42.0, calc("{Ans}", ans = 42.0), 0.0)
        assertEquals(1.0, calc("2{Rand}"), 0.0)
    }

    @Test fun problems() {
        problem("1÷0", Calc.Why.DIVIDE_BY_ZERO)
        problem("{√(}−4)", Calc.Why.NOT_A_NUMBER)
        problem("{ln(}0)", Calc.Why.NOT_A_NUMBER)
        problem("{tan(}90)", Calc.Why.NOT_A_NUMBER)
        problem("2.5!", Calc.Why.NOT_A_NUMBER)
        problem("1+", Calc.Why.INCOMPLETE)
        problem("×2", Calc.Why.INCOMPLETE)
        problem("200!", Calc.Why.TOO_BIG)
    }

    @Test fun showingNumbers() {
        assertEquals("15,408", Calc.format(15408.0))
        assertEquals("15408", Calc.format(15408.0, group = false))
        assertEquals("−1,234.5", Calc.format(-1234.5))
        assertEquals("0.3333333333", Calc.format(1.0 / 3))
        assertEquals("3.33", Calc.format(10.0 / 3, places = 2))
        assertEquals("1.5E20", Calc.format(1.5e20))
        assertEquals("2.5E−12", Calc.format(2.5e-12))
        assertEquals("0", Calc.format(0.0))
    }

    @Test fun showingKeys() {
        assertEquals("1,284 × 12", Calc.show(keys("1284×12")))
        assertEquals("sin(30) + √(16)", Calc.show(keys("{sin(}30)+{√(}16)")))
        assertEquals("−3 × −2", Calc.show(keys("−3×−2")))
    }

    @Test fun answerAsKeys() {
        assertEquals(listOf("−", "1", "2", ".", "5"), Calc.keysFor(-12.5))
        assertEquals(-12.5, Calc.evaluate(Calc.keysFor(-12.5), true), 0.0)
    }

    @Test fun finished() {
        assertTrue(Calc.looksFinished(keys("1+2")))
        assertFalse(Calc.looksFinished(keys("1+")))
        assertFalse(Calc.looksFinished(keys("12")))
        assertTrue(Calc.looksFinished(keys("{sin(}30")))
    }
}
