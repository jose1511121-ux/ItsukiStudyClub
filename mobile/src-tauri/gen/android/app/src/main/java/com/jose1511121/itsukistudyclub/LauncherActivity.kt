package com.jose1511121.itsukistudyclub

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * Entry point with no UI of its own.
 *
 * Normal mode: starts [MainActivity], the in-app WebView shell.
 * Browser mode: once the user chooses "Continue with Google", the session lives
 * in the phone's real browser (Google blocks its sign-in inside embedded
 * browsers), so the app opens the site there from then on.
 */
class LauncherActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    val prefs = getSharedPreferences(PREFS_NAME, MODE_PRIVATE)
    val browserMode = prefs.getBoolean(KEY_BROWSER_MODE, false)
    if (!browserMode || !BrowserTabs.open(this, BrowserTabs.HOME)) {
      startActivity(Intent(this, MainActivity::class.java))
    }
    finish()
  }

  companion object {
    const val PREFS_NAME = "itsuki"
    const val KEY_BROWSER_MODE = "browser_mode"
  }
}
