package com.candidohernandez.bouncetales.android

import android.app.Activity
import android.os.SystemClock
import android.view.KeyEvent

/**
 * Adapts Android's system Back action to the Escape key understood by Macroquad.
 *
 * Dispatching through Activity lets the focused QuadSurface receive the normal
 * KeyEvent path; Rust's existing Escape handling then opens/closes the pause
 * menu without introducing a second pause state.
 */
object AndroidBackBridge {
    @JvmStatic
    fun dispatchBack(activity: Activity) {
        val downTime = SystemClock.uptimeMillis()
        val down = KeyEvent(
            downTime,
            downTime,
            KeyEvent.ACTION_DOWN,
            KeyEvent.KEYCODE_ESCAPE,
            0
        )
        activity.dispatchKeyEvent(down)

        val up = KeyEvent(
            downTime,
            SystemClock.uptimeMillis(),
            KeyEvent.ACTION_UP,
            KeyEvent.KEYCODE_ESCAPE,
            0
        )
        activity.dispatchKeyEvent(up)
    }
}
