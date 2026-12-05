package org.plentysoftware.calculator

import android.app.Activity
import android.app.Application
import android.os.Bundle
import org.fossify.commons.extensions.toast

/**
 * Plenty Calculator's application (Fossify's, which sets up the shared code). No server: everything stays on the
 * phone, and the only time it goes online is for currency rates, once currency is turned on.
 */
class CalcApp : org.fossify.commons.FossifyApp() {
    override fun onCreate() {
        super.onCreate()
        org.plentysoftware.share.PlentyData.app = CalcData
        org.plentysoftware.welcome.PlentyWelcome.offerJoin = false
        org.plentysoftware.welcome.PlentyWelcome.privacyNote = getString(R.string.calc_privacy_title) to getString(R.string.calc_privacy)
        CalcShortcuts.set(this)
        // A Plenty Connect code scanned in the calculator (Your data, Scan another phone's code) would open the shared
        // join screen. The calculator has nothing to sync, so it never joins: that screen closes at once with a note.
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
}
