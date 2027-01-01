package io.github.carlomicieli.rustyshed

import android.app.Activity
import android.content.ActivityNotFoundException
import android.content.Intent
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Build
import android.provider.Settings
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

/** Tells whether the app has access to the network, and opens the settings that give it. */
@TauriPlugin
class NetworkPlugin(private val activity: Activity) : Plugin(activity) {
  private val manager = activity.getSystemService(ConnectivityManager::class.java)

  @Command
  fun checkAccess(invoke: Invoke) {
    invoke.resolve(JSObject().apply { put("hasAccess", hasAccess()) })
  }

  @Command
  fun openSettings(invoke: Invoke) {
    val intent = if (isOnlyAppBlocked()) appSettings() else connectionSettings()
    try {
      activity.startActivity(intent)
      invoke.resolve()
    } catch (_: ActivityNotFoundException) {
      openGeneralSettings(invoke)
    }
  }

  private fun openGeneralSettings(invoke: Invoke) {
    try {
      activity.startActivity(Intent(Settings.ACTION_SETTINGS))
      invoke.resolve()
    } catch (e: ActivityNotFoundException) {
      invoke.reject(e.message)
    }
  }

  /** Also false when the device is connected, but this app may not use the network. */
  private fun hasAccess() = manager.activeNetwork != null

  /** Whether the device is connected, but Android keeps this app off the network. */
  @Suppress("DEPRECATION") // Its replacement is a callback, and the answer is needed once
  private fun isOnlyAppBlocked(): Boolean {
    if (hasAccess()) return false
    return manager.allNetworks.any {
      manager.getNetworkCapabilities(it)
        ?.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET) == true
    }
  }

  private fun appSettings() = Intent(
    Settings.ACTION_APPLICATION_DETAILS_SETTINGS,
    Uri.fromParts("package", activity.packageName, null)
  )

  private fun connectionSettings() = Intent(
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) Settings.Panel.ACTION_INTERNET_CONNECTIVITY
    else Settings.ACTION_WIRELESS_SETTINGS
  )
}
