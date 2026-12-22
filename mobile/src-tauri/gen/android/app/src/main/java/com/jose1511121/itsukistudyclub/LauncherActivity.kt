package com.jose1511121.itsukistudyclub

import android.app.Activity
import android.content.Intent
import android.os.Bundle

/**
 * Entry point: always opens the in-app shell ([MainActivity]), which loads the
 * official site inside the app (system WebView) with a persistent session.
 *
 * The Google button inside the site is handed off to the phone's real browser
 * from [MainActivity] because Google blocks its sign-in page inside embedded
 * WebViews; the app stays open behind it and you come back with Back.
 */
class LauncherActivity : Activity() {
  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    startActivity(Intent(this, MainActivity::class.java))
    finish()
  }
}
