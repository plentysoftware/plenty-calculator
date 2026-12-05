package org.plentysoftware.calculator

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import org.plentysoftware.settings.PlentySettingsScreen
import org.plentysoftware.settings.SettingsPage
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection
import org.plentysoftware.settings.SharedPages
import org.plentysoftware.ui.PlentyDialogs
import org.plentysoftware.ui.ask
import org.fossify.commons.extensions.toast

/** Plenty Calculator's settings: the same pages as every Plenty app, with the calculator's own first. */
class CalcSettingsActivity : CalcBaseActivity() {
    private lateinit var screen: PlentySettingsScreen
    private val prefs by lazy { CalcPrefs(this) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        screen = PlentySettingsScreen(this, ::page) { row -> if (SharedPages.changesLook(row, this)) recreate() }
        screen.onCreate()
    }

    override fun onResume() {
        super.onResume()
        screen.onResume()
    }

    private fun s(id: Int) = getString(id)

    private fun page(id: String): SettingsPage? = when (id) {
        PlentySettingsScreen.MAIN -> main()
        CALCULATOR -> calculator()
        CONVERTER -> converter()
        TOOLS -> tools()
        ABOUT -> about()
        else -> SharedPages.shared(this, id) { screen.draw() }
    }

    private fun main(): SettingsPage {
        SharedPages.issuesUrl = "$REPO/issues"
        return SharedPages.main(
            context = this,
            icon = R.drawable.calc_ic_calc,
            description = s(R.string.calc_settings_desc),
            appSections = listOf(
                SettingsSection(
                    s(R.string.calc_section), listOf(
                        SettingsRow.Page(s(R.string.calc_page), R.drawable.calc_ic_calc, CALCULATOR, summary = {
                            s(if (prefs.degrees) R.string.calc_degrees else R.string.calc_radians)
                        }),
                        SettingsRow.Page(s(R.string.calc_mode_converter), R.drawable.calc_ic_convert, CONVERTER, summary = {
                            s(if (prefs.currency == CalcPrefs.CURRENCY_ON) R.string.calc_currency_is_on else R.string.calc_currency_is_off)
                        }),
                        SettingsRow.Page(s(R.string.calc_menu_tools), R.drawable.calc_ic_gst, TOOLS, summary = {
                            getString(R.string.calc_gst_summary, rate())
                        }),
                    )
                ),
            ),
            // no reminders or alerts: the Notifications section (and Android's notification settings) isn't shown
            notifications = false,
            connect = false,
            bin = false,
            privacyRows = listOf(SettingsRow.Note(s(R.string.calc_privacy_internet))),
            helpUrl = "$REPO#readme",
            aboutPage = ABOUT,
        )
    }

    private fun calculator() = SettingsPage(
        CALCULATOR, s(R.string.calc_page), R.drawable.calc_ic_calc, s(R.string.calc_page_desc), listOf(
            SettingsSection(
                s(R.string.calc_section_numbers), listOf(
                    SettingsRow.Choice(
                        s(R.string.calc_angles), s(R.string.calc_angles_info),
                        options = { listOf(true to s(R.string.calc_degrees), false to s(R.string.calc_radians)) },
                        get = { prefs.degrees }, set = { prefs.degrees = it },
                    ),
                    SettingsRow.Choice(
                        s(R.string.calc_places), s(R.string.calc_places_info),
                        options = { listOf(-1 to s(R.string.calc_places_auto)) + listOf(0, 2, 4, 6, 8, 10).map { it to it.toString() } },
                        get = { prefs.places }, set = { prefs.places = it },
                    ),
                    SettingsRow.Toggle(s(R.string.calc_grouping), s(R.string.calc_grouping_info), get = { prefs.grouping }, set = { prefs.grouping = it }),
                    SettingsRow.Toggle(s(R.string.calc_fractions), s(R.string.calc_fractions_info), get = { prefs.fractions }, set = { prefs.fractions = it }),
                    SettingsRow.Choice(
                        s(R.string.calc_mixed), s(R.string.calc_mixed_info),
                        options = { listOf(true to s(R.string.calc_mixed_yes), false to s(R.string.calc_mixed_no)) },
                        get = { prefs.mixed }, set = { prefs.mixed = it }, visible = { prefs.fractions },
                    ),
                )
            ),
            SettingsSection(
                s(R.string.calc_section_keys), listOf(
                    SettingsRow.Choice(
                        s(R.string.calc_start_in), s(R.string.calc_start_in_info),
                        options = {
                            listOf(CalcPrefs.START_LAST to s(R.string.calc_start_last)) +
                                listOf(Mode.BASIC, Mode.SCIENTIFIC, Mode.CONVERTER).map { it.id to s(it.label) }
                        },
                        get = { prefs.startIn }, set = { prefs.startIn = it },
                    ),
                    SettingsRow.Toggle(s(R.string.calc_vibrate), s(R.string.calc_vibrate_info), get = { prefs.vibrate }, set = { prefs.vibrate = it }),
                    SettingsRow.Note(s(R.string.calc_shortcuts_note)),
                )
            ),
            SettingsSection(
                s(R.string.calc_history), listOf(
                    SettingsRow.Toggle(s(R.string.calc_keep_history), s(R.string.calc_keep_history_info), get = { prefs.keepHistory }, set = { prefs.keepHistory = it }),
                    SettingsRow.Action(s(R.string.calc_clear_history), danger = true, value = { CalcHistory.all(this).size.toString() }) { a ->
                        PlentyDialogs.show(a, s(R.string.calc_clear_history), s(R.string.calc_clear_history_sure), s(R.string.calc_clear), {
                            CalcHistory.clear(a)
                            toast(R.string.calc_history_cleared)
                            screen.draw()
                        }, s(android.R.string.cancel))
                    },
                )
            ),
        )
    )

    private fun rate() = Calc.format(prefs.gstRate, null, false) + "%"

    private fun converter() = SettingsPage(
        CONVERTER, s(R.string.calc_mode_converter), R.drawable.calc_ic_convert, s(R.string.calc_converter_desc), listOf(
            SettingsSection(
                s(R.string.calc_currency), listOf(
                    SettingsRow.Toggle(s(R.string.calc_currency_rates), s(R.string.calc_currency_rates_info), get = { prefs.currency == CalcPrefs.CURRENCY_ON }, set = { on ->
                        prefs.currency = if (on) CalcPrefs.CURRENCY_ON else CalcPrefs.CURRENCY_OFF
                        if (on) CalcRates.fetch(this) { screen.draw() } else CalcRates.forget(this)
                    }),
                    SettingsRow.Action(s(R.string.calc_rates_update_now), value = { CalcRates.date(this).ifEmpty { null } }, visible = { prefs.currency == CalcPrefs.CURRENCY_ON }) { _ ->
                        toast(R.string.calc_rates_updating)
                        CalcRates.fetch(this) { new ->
                            toast(if (new) R.string.calc_rates_updated else R.string.calc_rates_failed_short)
                            screen.draw()
                        }
                    },
                    SettingsRow.Note(s(R.string.calc_rates_credit)),
                )
            ),
            SettingsSection(
                s(R.string.calc_saved_and_recent), listOf(
                    SettingsRow.Action(s(R.string.calc_clear_saved), danger = true, value = { prefs.saved.size.toString() }, visible = { prefs.saved.isNotEmpty() }) { a ->
                        PlentyDialogs.show(a, s(R.string.calc_clear_saved), s(R.string.calc_clear_saved_sure), s(R.string.calc_clear), {
                            prefs.saved = emptyList()
                            screen.draw()
                        }, s(android.R.string.cancel))
                    },
                    SettingsRow.Action(s(R.string.calc_clear_recent), value = { prefs.recent.size.toString() }, visible = { prefs.recent.isNotEmpty() }) { _ ->
                        prefs.recent = emptyList()
                        toast(R.string.calc_recent_cleared)
                        screen.draw()
                    },
                    SettingsRow.Note(s(R.string.calc_units_note)),
                )
            ),
        )
    )

    private fun tools() = SettingsPage(
        TOOLS, s(R.string.calc_menu_tools), R.drawable.calc_ic_gst, s(R.string.calc_tools_desc), listOf(
            SettingsSection(
                s(R.string.calc_mode_gst), listOf(
                    SettingsRow.Action(s(R.string.calc_gst_rate), s(R.string.calc_gst_rate_info), value = { rate() }) { a ->
                        PlentyDialogs.ask(a, s(R.string.calc_gst_rate), s(R.string.calc_gst_rate_hint), Calc.format(prefs.gstRate, null, false), note = s(R.string.calc_gst_rate_info)) { t ->
                            val v = CalcUi.number(t.removeSuffix("%"))
                            if (v == null || v < 0 || v > 100) toast(R.string.calc_gst_rate_bad) else {
                                prefs.gstRate = v
                                screen.draw()
                            }
                        }
                    },
                    SettingsRow.Action(s(R.string.calc_gst_reset), value = { null }, visible = { prefs.gstRate != 10.0 }) { _ ->
                        prefs.gstRate = 10.0
                        screen.draw()
                    },
                )
            ),
            SettingsSection(
                s(R.string.calc_mode_fuel), listOf(
                    SettingsRow.Choice(
                        s(R.string.calc_fuel_prices), s(R.string.calc_fuel_prices_info),
                        options = { listOf(true to s(R.string.calc_fuel_cents), false to s(R.string.calc_fuel_dollars)) },
                        get = { prefs.fuelCents }, set = { prefs.fuelCents = it },
                    ),
                    SettingsRow.Note(s(R.string.calc_tools_units_note)),
                )
            ),
        )
    )

    private fun about() = SettingsPage(
        ABOUT, s(R.string.calc_about), org.fossify.commons.R.drawable.plenty_ic_about, s(R.string.calc_about_desc), listOf(
            SettingsSection(
                null, listOf(
                    SettingsRow.Action(s(R.string.calc_version), value = { BuildConfig.VERSION_NAME }) {},
                    SettingsRow.Action(s(R.string.calc_licence), value = { "GPL-3.0" }) { open(it, "$REPO/blob/main/LICENSE") },
                    SettingsRow.Action(s(R.string.calc_source), value = { REPO.removePrefix("https://") }) { open(it, REPO) },
                )
            ),
            SettingsSection(
                s(R.string.calc_thanks), listOf(
                    SettingsRow.Action(s(R.string.calc_rates_by), value = { "frankfurter.dev" }) { open(it, "https://frankfurter.dev") },
                    SettingsRow.Action(s(R.string.calc_built_on), value = { "Fossify Commons" }) { open(it, "https://github.com/FossifyOrg/Commons") },
                )
            ),
            SettingsSection(null, listOf(SettingsRow.Note(s(R.string.calc_privacy)))),
        )
    )

    private fun open(activity: Activity, url: String) {
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url)))
        } catch (_: Exception) {
        }
    }

    companion object {
        const val CALCULATOR = "calculator"
        const val ABOUT = "about"
        const val CONVERTER = "converter"
        const val TOOLS = "tools"
        private const val REPO = "https://github.com/plentysoftware/plenty-calculator"
    }
}
