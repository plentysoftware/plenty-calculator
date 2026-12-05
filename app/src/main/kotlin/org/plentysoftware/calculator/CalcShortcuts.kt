package org.plentysoftware.calculator

import android.app.PendingIntent
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import android.graphics.drawable.Icon
import android.os.Build
import android.service.quicksettings.TileService

/**
 * Ways in from outside the app: holding the app icon (Converter, GST, Tip and split) and the Quick Settings tile.
 * The shortcuts are set from code so a debug build's shortcuts open the debug build.
 */
object CalcShortcuts {
    private val SHORTCUTS = listOf(
        Triple(Mode.CONVERTER, R.drawable.calc_shortcut_convert, "converter"),
        Triple(Mode.GST, R.drawable.calc_shortcut_gst, "gst"),
        Triple(Mode.SPLIT, R.drawable.calc_shortcut_split, "split"),
    )

    fun open(c: Context, mode: Mode?) = Intent(c, MainActivity::class.java).apply {
        action = Intent.ACTION_VIEW
        flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
        if (mode != null) putExtra(Mode.EXTRA, mode.id)
    }

    fun set(c: Context) {
        try {
            val sm = c.getSystemService(ShortcutManager::class.java) ?: return
            sm.dynamicShortcuts = SHORTCUTS.map { (mode, icon, id) ->
                ShortcutInfo.Builder(c, id)
                    .setShortLabel(c.getString(mode.label))
                    .setIcon(Icon.createWithResource(c, icon))
                    .setIntent(open(c, mode))
                    .build()
            }
        } catch (_: Exception) {
        }
    }
}

/** The Quick Settings tile: opens the calculator in Basic. */
class CalcTileService : TileService() {
    override fun onClick() {
        super.onClick()
        val i = CalcShortcuts.open(this, Mode.BASIC)
        try {
            if (Build.VERSION.SDK_INT >= 34) {
                startActivityAndCollapse(PendingIntent.getActivity(this, 0, i, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT))
            } else {
                @Suppress("DEPRECATION", "StartActivityAndCollapseDeprecated")
                startActivityAndCollapse(i)
            }
        } catch (_: Exception) {
        }
    }

    override fun onStartListening() {
        super.onStartListening()
        qsTile?.apply {
            state = android.service.quicksettings.Tile.STATE_INACTIVE
            updateTile()
        }
    }

    companion object {
        fun component(c: Context) = ComponentName(c, CalcTileService::class.java)
    }
}
