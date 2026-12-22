package com.jose1511121.itsukistudyclub

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * Single entry point. The app is a launcher around the official site:
 *
 * - First launch: opens the official "Continue with Google" sign-in flow in the
 *   phone's real browser (Chrome Custom Tab / default browser), where Google
 *   allows signing in and asking for its permissions.
 * - Later launches: opens the site in the same browser, which already keeps the
 *   saved session, so the app starts with the account ready.
 * - If the phone has no browser at all, falls back to the in-app WebView shell.
 *
 * Why the browser: Google blocks its sign-in page inside embedded WebViews
 * ("not secure"), and the session cookie belongs to the browser that signed in,
 * so it cannot be copied into an in-app WebView.
 */
class LauncherActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
    val firstLaunch = !prefs.getBoolean(KEY_LOGIN_STARTED, false)
    val target = if (firstLaunch) BrowserTabs.GOOGLE_LOGIN else BrowserTabs.HOME
    if (BrowserTabs.open(this, target)) {
      if (firstLaunch) {
        prefs.edit().putBoolean(KEY_LOGIN_STARTED, true).apply()
      }
    } else {
      // No browser installed: use the integrated WebView shell instead.
      startActivity(Intent(this, MainActivity::class.java))
    }
    finish()
  }

  companion object {
    const val PREFS_NAME = "itsuki"
    const val KEY_LOGIN_STARTED = "login_started"
  }
}
