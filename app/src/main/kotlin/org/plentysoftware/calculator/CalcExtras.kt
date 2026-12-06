package org.plentysoftware.calculator

import android.app.Activity
import android.app.StatusBarManager
import android.appwidget.AppWidgetManager
import android.content.ComponentName
import android.content.Context
import android.graphics.drawable.Icon
import android.os.Build
import org.fossify.commons.extensions.toast
import org.plentysoftware.settings.SettingsRow
import org.plentysoftware.settings.SettingsSection

/** The calculator's rows at the end of Make it yours: the home screen widget and the Quick Settings tile. */
object CalcExtras {
    fun makeItYours(c: Context): List<SettingsSection> = listOf(
        SettingsSection(
            c.getString(R.string.calc_widgets_label), listOf(
                SettingsRow.Action(c.getString(R.string.calc_add_widget), c.getString(R.string.calc_add_widget_info)) { a -> addWidget(a) },
                SettingsRow.Action(c.getString(R.string.calc_add_tile), c.getString(R.string.calc_add_tile_info)) { a -> addTile(a) },
            )
        ),
    )

    /** Asks the home screen to add the widget; if it can't, says how to add it by hand. */
    private fun addWidget(a: Activity) {
        val asked = try {
            val m = a.getSystemService(AppWidgetManager::class.java)
            m != null && m.isRequestPinAppWidgetSupported && m.requestPinAppWidget(ComponentName(a, CalcWidget::class.java), null, null)
        } catch (_: Exception) {
            false
        }
        if (!asked) a.toast(R.string.calc_add_widget_by_hand, android.widget.Toast.LENGTH_LONG)
    }

    /** Android 13 and later can add the tile with one tap; before that, it's added from Quick Settings' edit page. */
    private fun addTile(a: Activity) {
        if (Build.VERSION.SDK_INT >= 33) {
            try {
                val bar = a.getSystemService(StatusBarManager::class.java)
                if (bar != null) {
                    bar.requestAddTileService(
                        CalcTileService.component(a), a.getString(R.string.calc_tile),
                        Icon.createWithResource(a, R.drawable.calc_ic_calc), a.mainExecutor,
                    ) { }
                    return
                }
            } catch (_: Exception) {
            }
        }
        a.toast(R.string.calc_add_tile_by_hand, android.widget.Toast.LENGTH_LONG)
    }
}
