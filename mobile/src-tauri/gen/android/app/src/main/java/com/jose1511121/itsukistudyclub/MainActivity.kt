package com.jose1511121.itsukistudyclub

import android.app.AlertDialog
import android.graphics.Bitmap
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.Message
import android.view.View
import android.view.ViewGroup
import android.webkit.CookieManager
import android.webkit.GeolocationPermissions
import android.webkit.JsPromptResult
import android.webkit.JsResult
import android.webkit.PermissionRequest
import android.webkit.ValueCallback
import android.webkit.WebChromeClient
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {

  private var authDialogShowing = false

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
  }

  override fun onWebViewCreate(webView: WebView) {
    val settings = webView.settings
    settings.javaScriptEnabled = true
    settings.domStorageEnabled = true
    settings.databaseEnabled = true
    settings.javaScriptCanOpenWindowsAutomatically = true
    // Needed so links / window.open() that open a "new tab" are handled by
    // onCreateWindow below instead of being dropped silently.
    settings.setSupportMultipleWindows(true)
    settings.mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE

    // Keep the session cookie after signing in (including third-party cookies
    // used during sign-in / payment redirects).
    val cookies = CookieManager.getInstance()
    cookies.setAcceptCookie(true)
    cookies.setAcceptThirdPartyCookies(webView, true)

    // wry installs its own WebViewClient / WebChromeClient right after this
    // hook returns, so wrap them on the next turn of the UI loop.
    val webViewId = (webView as RustWebView).id
    webView.post {
      webView.webChromeClient = ItsukiChromeClient(this, RustWebChromeClient(this, webViewId), webView)
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
        val baseClient = webView.webViewClient
        if (baseClient != null && baseClient !is ItsukiWebViewClient) {
          webView.webViewClient = ItsukiWebViewClient(this, baseClient)
        }
      }
    }
  }

  /** Google refuses OAuth inside embedded WebViews ("not secure" / hangs). */
  internal fun isBlockedAuthUrl(uri: Uri): Boolean {
    val host = uri.host?.lowercase() ?: return false
    if (host == "accounts.google.com" || host == "accounts.youtube.com") return true
    if ((host == "itsukistudyclub.com" || host.endsWith(".itsukistudyclub.com")) &&
      uri.path?.startsWith("/auth/google") == true
    ) {
      return true
    }
    return false
  }

  internal fun showGoogleBlockedDialog() {
    if (isFinishing || isDestroyed || authDialogShowing) return
    authDialogShowing = true
    val message =
      "Google no permite iniciar sesión dentro de esta app: por eso su página dice \"no seguro\" o se queda cargando.\n\n" +
        "Usa tu correo y contraseña en esta pantalla.\n\n" +
        "Google does not allow signing in inside embedded apps like this one, so its page shows \"not secure\" or hangs. " +
        "Please use your email and password on this screen instead.\n\n" +
        "¿Creaste tu cuenta con Google? Usa \"Forgot password?\" con tu código de recuperación, o escribe a support@itsukistudyclub.com."
    AlertDialog.Builder(this)
      .setTitle("Inicio con Google no disponible / Google sign-in unavailable")
      .setMessage(message)
      .setPositiveButton("OK", null)
      .setOnDismissListener { authDialogShowing = false }
      .show()
  }
}

/** Forwards everything to wry's client, blocking only Google's sign-in pages. */
class ItsukiWebViewClient(
  private val activity: MainActivity,
  private val base: WebViewClient,
) : WebViewClient() {
  override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? =
    base.shouldInterceptRequest(view, request)

  override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
    if (activity.isBlockedAuthUrl(request.url)) {
      activity.showGoogleBlockedDialog()
      return true
    }
    return base.shouldOverrideUrlLoading(view, request)
  }

  override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) =
    base.onPageStarted(view, url, favicon)

  override fun doUpdateVisitedHistory(view: WebView, url: String, isReload: Boolean) =
    base.doUpdateVisitedHistory(view, url, isReload)

  override fun onPageFinished(view: WebView, url: String) =
    base.onPageFinished(view, url)

  override fun onReceivedError(view: WebView, request: WebResourceRequest, error: WebResourceError) =
    base.onReceivedError(view, request, error)
}

/** Forwards everything to wry's chrome client and opens "new window" links in the app. */
class ItsukiChromeClient(
  private val activity: MainActivity,
  private val base: RustWebChromeClient,
  private val mainWebView: WebView,
) : WebChromeClient() {
  override fun onShowCustomView(view: View, callback: CustomViewCallback) =
    base.onShowCustomView(view, callback)

  override fun onHideCustomView() = base.onHideCustomView()

  override fun onPermissionRequest(request: PermissionRequest) = base.onPermissionRequest(request)

  override fun getDefaultVideoPoster(): Bitmap = base.getDefaultVideoPoster()

  override fun onJsAlert(view: WebView, url: String, message: String, result: JsResult): Boolean =
    base.onJsAlert(view, url, message, result)

  override fun onJsConfirm(view: WebView, url: String, message: String, result: JsResult): Boolean =
    base.onJsConfirm(view, url, message, result)

  override fun onJsPrompt(
    view: WebView,
    url: String,
    message: String,
    defaultValue: String,
    result: JsPromptResult,
  ): Boolean = base.onJsPrompt(view, url, message, defaultValue, result)

  override fun onGeolocationPermissionsShowPrompt(
    origin: String,
    callback: GeolocationPermissions.Callback,
  ) = base.onGeolocationPermissionsShowPrompt(origin, callback)

  override fun onShowFileChooser(
    webView: WebView,
    filePathCallback: ValueCallback<Array<Uri?>?>,
    fileChooserParams: FileChooserParams,
  ): Boolean = base.onShowFileChooser(webView, filePathCallback, fileChooserParams)

  override fun onConsoleMessage(consoleMessage: android.webkit.ConsoleMessage): Boolean =
    base.onConsoleMessage(consoleMessage)

  override fun onReceivedTitle(view: WebView, title: String) = base.onReceivedTitle(view, title)

  override fun onCreateWindow(
    view: WebView,
    isDialog: Boolean,
    isUserGesture: Boolean,
    resultMsg: Message,
  ): Boolean {
    val transport = resultMsg.obj as? WebView.WebViewTransport ?: return false
    // A throw-away WebView lets Chromium resolve the target URL of the new
    // window; the URL is then loaded in the main WebView, where the Rust
    // navigation policy decides: site/Stripe/Google stay in the app and
    // everything else opens in the system browser.
    val temp = WebView(view.context)
    temp.webViewClient = object : WebViewClient() {
      private var handled = false

      private fun close(v: WebView) {
        (v.parent as? ViewGroup)?.removeView(v)
        v.destroy()
      }

      override fun shouldOverrideUrlLoading(v: WebView, request: WebResourceRequest): Boolean {
        if (handled) return true
        handled = true
        val uri = request.url
        close(v)
        if (uri.scheme == "http" || uri.scheme == "https") {
          mainWebView.post { mainWebView.loadUrl(uri.toString()) }
        }
        return true
      }
    }
    transport.webView = temp
    resultMsg.sendToTarget()
    return true
  }
}
