package org.plentysoftware.calculator

import android.content.Context
import android.os.Handler
import android.os.Looper
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.Currency
import java.util.Locale
import java.util.concurrent.Executors

/**
 * Currency rates: fetched from Frankfurter only once currency is turned on, kept on the phone so the converter
 * works offline, and fetched again when they're more than [STALE] old and currency is opened (or Update now is
 * tapped). This is the only thing in Plenty Calculator that uses the internet: one HTTPS request for public rates,
 * with nothing about you or your sums in it.
 */
object CalcRates {
    private const val STALE = 6 * 60 * 60 * 1000L
    private const val MAX_BYTES = 2 * 1024 * 1024
    private val pool = Executors.newSingleThreadExecutor()
    private val main = Handler(Looper.getMainLooper())

    @Volatile
    var busy = false
        private set

    private fun prefs(c: Context) = c.getSharedPreferences("plenty_calculator_rates", Context.MODE_PRIVATE)

    /** The kept rates (one euro in each currency), or empty if there are none yet. */
    fun rates(c: Context): Map<String, Double> = try {
        val o = JSONObject(prefs(c).getString("rates", "{}")!!)
        o.keys().asSequence().mapNotNull { k -> o.optDouble(k).takeIf { it > 0 && !it.isInfinite() }?.let { k to it } }
            .filter { it.first in usable }.toMap()
    } catch (_: Exception) {
        emptyMap()
    }

    /** The day the kept rates are from (2026-12-05), or "". */
    fun date(c: Context): String = prefs(c).getString("date", "")!!

    /** When they were fetched, or 0. */
    fun fetchedAt(c: Context): Long = prefs(c).getLong("at", 0L)

    fun stale(c: Context) = System.currentTimeMillis() - fetchedAt(c) > STALE

    /** Forgets the kept rates (when currency is turned off). */
    fun forget(c: Context) = prefs(c).edit().clear().apply()

    /** Only currencies the phone knows by name (no gold, no crypto). */
    private val usable: Set<String> by lazy {
        try {
            Currency.getAvailableCurrencies().map { it.currencyCode }.toSet()
        } catch (_: Exception) {
            emptySet()
        }
    }

    /** "Australian Dollar" for AUD, or the code itself. */
    fun name(code: String): String = try {
        Currency.getInstance(code).getDisplayName(Locale.getDefault()).replaceFirstChar { it.titlecase(Locale.getDefault()) }
    } catch (_: Exception) {
        code
    }

    /** The phone's own currency (AUD in Australia), for a first conversion that makes sense. */
    fun local(): String = try {
        Currency.getInstance(Locale.getDefault()).currencyCode
    } catch (_: Exception) {
        "AUD"
    }

    /**
     * Fetches the rates in the background (only if currency is on), then [done] on the main thread with true if
     * they're new. A fetch already going isn't doubled up.
     */
    fun fetch(c: Context, done: (Boolean) -> Unit) {
        val app = c.applicationContext
        if (CalcPrefs(app).currency != CalcPrefs.CURRENCY_ON || busy) {
            done(false)
            return
        }
        busy = true
        pool.execute {
            val ok = try {
                download(app)
            } catch (_: Exception) {
                false
            }
            busy = false
            main.post { done(ok) }
        }
    }

    private fun download(c: Context): Boolean {
        val conn = URL(Rates.URL).openConnection() as HttpURLConnection
        try {
            conn.connectTimeout = 15000
            conn.readTimeout = 20000
            conn.instanceFollowRedirects = false
            conn.useCaches = false
            conn.setRequestProperty("Accept", "application/json")
            // no app name or version: the request says nothing about who's asking
            conn.setRequestProperty("User-Agent", "Mozilla/5.0")
            if (conn.responseCode != 200) return false
            val bytes = conn.inputStream.use { input ->
                val out = java.io.ByteArrayOutputStream()
                val buf = ByteArray(16 * 1024)
                while (true) {
                    val n = input.read(buf)
                    if (n < 0) break
                    out.write(buf, 0, n)
                    if (out.size() > MAX_BYTES) return false
                }
                out.toByteArray()
            }
            val parsed = Rates.parse(bytes.toString(Charsets.UTF_8)) ?: return false
            // turned off while it was fetching: keep nothing
            if (CalcPrefs(c).currency != CalcPrefs.CURRENCY_ON) return false
            prefs(c).edit()
                .putString("rates", JSONObject(parsed.rates.filterKeys { it in usable }).toString())
                .putString("date", parsed.date)
                .putLong("at", System.currentTimeMillis())
                .apply()
            return true
        } finally {
            conn.disconnect()
        }
    }
}
