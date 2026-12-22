package com.jose1511121.itsukistudyclub

import android.app.Activity
import android.content.Intent
import android.net.Uri
import androidx.browser.customtabs.CustomTabsIntent

/** Opens the official site in the phone's browser (Chrome Custom Tab when available). */
object BrowserTabs {
  const val HOME = "https://itsukistudyclub.com/"
  const val GOOGLE_LOGIN = "https://itsukistudyclub.com/auth/google"

  fun open(activity: Activity, url: String): Boolean {
    return try {
      val tabs = CustomTabsIntent.Builder()
        .setShowTitle(true)
        .setUrlBarHidingEnabled(true)
        .build()
      tabs.launchUrl(activity, Uri.parse(url))
      true
    } catch (first: Throwable) {
      try {
        val view = Intent(Intent.ACTION_VIEW, Uri.parse(url))
        view.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        activity.startActivity(view)
        true
      } catch (second: Throwable) {
        false
      }
    }
  }
}
