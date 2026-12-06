package org.plentysoftware.calculator

import android.app.Activity
import android.app.Application
import android.os.Bundle
import org.fossify.commons.extensions.toast
import org.plentysoftware.bin.PlentyBin
import org.plentysoftware.settings.PlentySettingsFile
import org.plentysoftware.settings.PlentySettingsRules
import org.plentysoftware.settings.SharedPages

/**
 * Plenty Calculator's application (Fossify's, which sets up the shared code). No server: everything stays on the
 * phone. It goes online only for currency rates, once you turn currency on; Move to a new phone goes straight to
 * your other phone over your own Wi-Fi.
 */
class CalcApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        org.plentysoftware.share.PlentyData.app = CalcData
        org.plentysoftware.welcome.PlentyWelcome.offerJoin = false
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.calc_privacy_title) to getString(R.string.calc_privacy)
        CalcPrefs.moveData(this)
        registerSettings()
        // History and saved conversions go to the shared recycle bin when deleted: this puts them back
        PlentyBin.restorers[CalcHistory.BIN_SUM] = CalcHistory::restore
        PlentyBin.restorers[CalcHistory.BIN_HISTORY] = CalcHistory::restore
        PlentyBin.restorers[CalcHistory.BIN_SAVED] = CalcHistory::restore
        // the widget and the Quick Settings tile, under Make it yours
        SharedPages.makeItYoursExtras = { c -> CalcExtras.makeItYours(c) }
        // numbers in the region's marks (Settings, Format) from the first screen
        CalcFormat.load(this)
        CalcShortcuts.set(this)
        // A Plenty Connect code scanned in the calculator (Your data, Move to a new phone) would open the shared join
        // screen. The calculator has nothing to sync, so it never joins: that screen closes at once with a note.
        registerActivityLifecycleCallbacks(object : ActivityLifecycleCallbacks {
            override fun onActivityCreated(activity: Activity, savedInstanceState: Bundle?) {
                if (activity is org.plentysoftware.connect.ConnectJoinActivity || activity is org.plentysoftware.connect.ConnectAutoJoinActivity) {
                    activity.toast(R.string.calc_no_connect)
                    activity.finish()
                }
            }

            override fun onActivityStarted(activity: Activity) {}
            override fun onActivityResumed(activity: Activity) {}
            override fun onActivityPaused(activity: Activity) {}
            override fun onActivityStopped(activity: Activity) {}
            override fun onActivitySaveInstanceState(activity: Activity, outState: Bundle) {}
            override fun onActivityDestroyed(activity: Activity) {}
        })
    }

    /**
     * The calculator's own settings file, with every setting you can change and its default, so a settings file,
     * Export everything and Move to a new phone carry them all to a new phone (the shared code only takes files an app
     * registers). Its other files aren't settings: History goes with your data (CalcData), currency rates are
     * fetched again, and the widget's sum stays on the phone.
     */
    private fun registerSettings() {
        PlentySettingsFile.addFile(CalcPrefs.FILE, defaults = CalcPrefs.DEFAULTS)
        // the mode and sum on screen and what's typed in the boxes are this phone's, not settings
        PlentySettingsFile.phoneOnly(CalcPrefs.FILE, *CalcPrefs.PHONE_ONLY)
        // A file can turn currency off but never on: going online is only ever your choice on this phone.
        PlentySettingsFile.protect(CalcPrefs.FILE, "currency", safeValue = CalcPrefs.CURRENCY_OFF)
        PlentySettingsRules.appTextRules += mapOf(
            "start_in" to { v: String -> v == CalcPrefs.START_LAST || Mode.of(v) != null },
            "mode" to { v: String -> Mode.of(v) != null },
            "gst_rate" to { v: String -> v.toDoubleOrNull()?.let { it in 0.0..100.0 } == true },
        )
    }
}
