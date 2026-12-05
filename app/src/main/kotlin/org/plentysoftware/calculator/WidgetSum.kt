package org.plentysoftware.calculator

/**
 * The sum on the home screen widget, and what each of its keys does: the same rules as the app's own keys (an
 * operator after an answer carries on from it, a digit starts afresh, × then − is a minus number). Plain Kotlin
 * so the unit tests can press the keys.
 */
class WidgetSum(var keys: MutableList<String> = ArrayList(), var answer: Double = 0.0, var shown: Boolean = false, var done: String = "") {
    /** Why the last = didn't work out, or null. */
    var problem: Calc.Why? = null

    private fun room(n: Int = 1) = keys.size + n <= Calc.MAX_KEYS

    private fun fresh(carry: Boolean) {
        if (!shown) return
        keys.clear()
        if (carry) keys.addAll(Calc.keysFor(answer))
        shown = false
    }

    private fun number(): String {
        val sb = StringBuilder()
        for (k in keys.asReversed()) if (k.length == 1 && (k[0].isDigit() || k == ".")) sb.insert(0, k) else break
        return sb.toString()
    }

    /** Presses [key]: "0".."9", ".", "+", "−", "×", "÷", "%", "( )", "del", "ac" or "=". True if = worked out. */
    fun press(key: String): Boolean {
        problem = null
        when {
            key.length == 1 && key[0].isDigit() -> {
                fresh(false)
                if (number() == "0") keys.removeAt(keys.size - 1)
                if (room()) keys.add(key)
            }
            key == "." -> {
                fresh(false)
                if (number().contains('.') || !room(2)) return false
                if (number().isEmpty()) keys.add("0")
                keys.add(".")
            }
            key in Calc.OPERATORS -> {
                fresh(true)
                if (!room(2)) return false
                val last = keys.lastOrNull()
                when {
                    last == null -> if (key == Calc.SUB) keys.add(key) else { keys.add("0"); keys.add(key) }
                    last in Calc.OPERATORS -> {
                        if (key == Calc.SUB && last != Calc.SUB && last != Calc.ADD) keys.add(key)
                        else {
                            keys.removeAt(keys.size - 1)
                            if (keys.lastOrNull() in Calc.OPERATORS) keys.removeAt(keys.size - 1)
                            if (keys.isNotEmpty() || key == Calc.SUB) keys.add(key)
                        }
                    }
                    last == Calc.OPEN -> if (key == Calc.SUB) keys.add(key)
                    last == "." -> { keys.add("0"); keys.add(key) }
                    else -> keys.add(key)
                }
            }
            key == Calc.PCT -> {
                fresh(true)
                val last = keys.lastOrNull() ?: return false
                if (last in Calc.OPERATORS || last == Calc.OPEN || !room()) return false
                keys.add(Calc.PCT)
            }
            key == "( )" -> {
                fresh(true)
                val open = keys.count { it == Calc.OPEN }
                val close = keys.count { it == Calc.CLOSE }
                val last = keys.lastOrNull()
                val endsValue = last != null && last !in Calc.OPERATORS && last != Calc.OPEN
                if (room()) keys.add(if (open > close && endsValue) Calc.CLOSE else Calc.OPEN)
            }
            key == "del" -> if (shown) clear() else if (keys.isNotEmpty()) keys.removeAt(keys.size - 1)
            key == "ac" -> clear()
            key == "=" -> {
                if (shown || keys.isEmpty()) return false
                return try {
                    val v = Calc.evaluate(keys, true, answer)
                    done = Calc.show(keys)
                    answer = v
                    shown = true
                    keys.clear()
                    keys.addAll(Calc.keysFor(v))
                    true
                } catch (e: Calc.Problem) {
                    problem = e.why
                    false
                }
            }
        }
        return false
    }

    fun clear() {
        keys.clear()
        shown = false
        done = ""
        problem = null
    }

    /** The small line: the finished sum, or the answer so far as you type. */
    fun top(group: Boolean): String = when {
        shown -> "$done ="
        Calc.looksFinished(keys) -> try {
            "= " + Calc.format(Calc.evaluate(keys, true, answer), null, group)
        } catch (_: Calc.Problem) {
            ""
        }
        else -> ""
    }

    /** The big line: the answer, or the sum being typed. */
    fun main(group: Boolean): String = if (shown) Calc.format(answer, null, group) else Calc.show(keys, group).ifEmpty { "0" }
}
