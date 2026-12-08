package com.candidohernandez.bouncetales.android

import android.app.Activity
import android.os.Build
import android.os.SystemClock
import android.view.KeyEvent

/**
 * Adapts Android's system Back action to the Escape key understood by Macroquad.
 *
 * Android 13+ uses the platform back-invoked callback. Earlier Android versions
 * are intercepted by MainActivity.onKeyDown in the injected Java template.
 */
object AndroidBackBridge {
    @JvmStatic
    fun registerBackCallback(activity: Activity) {
        if (Build.VERSION.SDK_INT >= 33) {
            activity.onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT
            ) {
                dispatchBack(activity)
            }
        }
    }

    @JvmStatic
    fun dispatchBack(activity: Activity) {
        val downTime = SystemClock.uptimeMillis()
        activity.dispatchKeyEvent(
            KeyEvent(
                downTime,
                downTime,
                KeyEvent.ACTION_DOWN,
                KeyEvent.KEYCODE_ESCAPE,
                0
            )
        )
        activity.dispatchKeyEvent(
            KeyEvent(
                downTime,
                SystemClock.uptimeMillis(),
                KeyEvent.ACTION_UP,
                KeyEvent.KEYCODE_ESCAPE,
                0
            )
        )
    }
}
