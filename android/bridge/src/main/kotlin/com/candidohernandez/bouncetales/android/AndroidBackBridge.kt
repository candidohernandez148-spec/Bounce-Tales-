package com.candidohernandez.bouncetales.android

import android.app.Activity
import android.app.AlertDialog
import android.app.ActivityManager
import android.app.Application
import android.app.ApplicationExitInfo
import android.content.DialogInterface
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.os.Process
import android.os.SystemClock
import android.util.Log
import android.view.KeyEvent
import android.view.View
import java.io.File
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/**
 * On-device diagnostics for the standalone Debug APK.
 *
 * Uses explicit listener classes instead of Kotlin SAM/lambda conversion so
 * Android 8-13 never has to resolve LambdaMetafactory during Activity startup.
 */
object AndroidBackBridge {
    private const val TAG = "BounceTales"
    private const val LOG_NAME = "bounce-tales-debug.log"
    private const val SESSION_NAME = "bounce-tales-session-active"
    private const val MAX_LOG_BYTES = 256 * 1024
    private val lock = Any()

    @JvmStatic
    fun enableImmersiveMode(activity: Activity) {
        val flags = (
            View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                or View.SYSTEM_UI_FLAG_FULLSCREEN
            )
        activity.window.decorView.systemUiVisibility = flags
    }

    @JvmStatic
    fun registerBackCallback(activity: Activity) {
        if (Build.VERSION.SDK_INT >= 33) {
            activity.onBackInvokedDispatcher.registerOnBackInvokedCallback(
                android.window.OnBackInvokedDispatcher.PRIORITY_DEFAULT,
                object : android.window.OnBackInvokedCallback {
                    override fun onBackInvoked() {
                        dispatchBack(activity)
                    }
                }
            )
        }
    }

    @JvmStatic
    fun dispatchBack(activity: Activity) {
        val downTime = SystemClock.uptimeMillis()
        activity.dispatchKeyEvent(
            KeyEvent(downTime, downTime, KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ESCAPE, 0)
        )
        activity.dispatchKeyEvent(
            KeyEvent(downTime, SystemClock.uptimeMillis(), KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ESCAPE, 0)
        )
    }

    @JvmStatic
    fun installDiagnostics(activity: Activity) {
        val logFile = File(activity.filesDir, LOG_NAME)
        val marker = File(activity.filesDir, SESSION_NAME)
        val previousSessionWasActive = marker.exists()
        append(logFile, "=== Inicio de sesión ${timestamp()} ===")
        append(logFile, "Android ${Build.VERSION.RELEASE} (API ${Build.VERSION.SDK_INT}); ${Build.MANUFACTURER} ${Build.MODEL}")
        append(logFile, "Paquete: ${activity.packageName}")
        append(logFile, "Proceso: ${activity.applicationInfo.processName}; PID=${Process.myPid()}")
        appendHistoricalExitReasons(activity, logFile)
        if (previousSessionWasActive) {
            append(logFile, "AVISO: la sesión anterior terminó sin cierre normal. Puede ser un cierre forzado o un fallo nativo.")
        }
        marker.writeText("started=${timestamp()}\n")

        val previousHandler = Thread.getDefaultUncaughtExceptionHandler()
        Thread.setDefaultUncaughtExceptionHandler(object : Thread.UncaughtExceptionHandler {
            override fun uncaughtException(thread: Thread, error: Throwable) {
                append(logFile, "EXCEPCIÓN NO CONTROLADA en ${thread.name}: ${error.stackTraceToString()}")
                Log.e(TAG, "Uncaught exception", error)
                previousHandler?.uncaughtException(thread, error)
            }
        })

        activity.application.registerActivityLifecycleCallbacks(object : Application.ActivityLifecycleCallbacks {
            override fun onActivityCreated(a: Activity, state: Bundle?) {
                if (a === activity) append(logFile, "Activity creada")
            }
            override fun onActivityStarted(a: Activity) {
                if (a === activity) append(logFile, "Activity iniciada")
            }
            override fun onActivityResumed(a: Activity) {
                if (a === activity) append(logFile, "Activity reanudada")
            }
            override fun onActivityPaused(a: Activity) {
                if (a === activity) append(logFile, "Activity pausada")
            }
            override fun onActivityStopped(a: Activity) {
                if (a === activity) {
                    append(logFile, "Activity detenida; finishing=${a.isFinishing}; changingConfig=${a.isChangingConfigurations}")
                    // A normal Activity finish can leave its task snapshot in Recents.
                    // Explicitly remove the task when the game is exiting.
                    if (a.isFinishing && !a.isChangingConfigurations) {
                        a.finishAndRemoveTask()
                        append(logFile, "Solicitada eliminación de la tarea de Recientes")
                    }
                }
            }
            override fun onActivitySaveInstanceState(a: Activity, state: Bundle) = Unit
            override fun onActivityDestroyed(a: Activity) {
                if (a === activity) {
                    append(logFile, "Activity destruida; finishing=${a.isFinishing}; changingConfig=${a.isChangingConfigurations}")
                    if (a.isFinishing && !a.isChangingConfigurations) {
                        val markerDeleted = marker.delete()
                        append(logFile, "Cierre normal de Activity; marcador eliminado=$markerDeleted")
                    }
                }
            }
        })

        if (previousSessionWasActive && activity.packageName.endsWith(".debug")) {
            activity.window.decorView.post(object : Runnable {
                override fun run() {
                    if (!activity.isFinishing && !activity.isDestroyed) {
                        AlertDialog.Builder(activity)
                            .setTitle("Diagnóstico de Bounce Tales")
                            .setMessage("La sesión anterior terminó inesperadamente o fue cerrada por Android. Se guardó un informe local. Puedes compartirlo para investigar el problema.")
                            .setPositiveButton("Compartir informe", object : DialogInterface.OnClickListener {
                                override fun onClick(dialog: DialogInterface, which: Int) {
                                    shareReport(activity, logFile)
                                }
                            })
                            .setNegativeButton("Continuar", null)
                            .setNeutralButton("Ver informe", object : DialogInterface.OnClickListener {
                                override fun onClick(dialog: DialogInterface, which: Int) {
                                    val report = if (logFile.exists()) logFile.readText() else ""
                                    AlertDialog.Builder(activity)
                                        .setTitle("Informe de diagnóstico")
                                        .setMessage(report.takeLast(12000).ifBlank { "No hay datos de diagnóstico." })
                                        .setPositiveButton("Compartir", object : DialogInterface.OnClickListener {
                                            override fun onClick(dialog: DialogInterface, which: Int) {
                                                shareReport(activity, logFile)
                                            }
                                        })
                                        .setNegativeButton("Cerrar", null)
                                        .show()
                                }
                            })
                            .show()
                    }
                }
            })
        }
    }

    /**
     * Android 11+ keeps authoritative process-exit records, including native
     * crashes and low-memory kills. Preserve these before the next session
     * overwrites the active-session marker.
     */
    private fun appendHistoricalExitReasons(activity: Activity, logFile: File) {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            append(logFile, "Historial de salida del proceso: no disponible antes de Android 11")
            return
        }

        try {
            val manager = activity.getSystemService(ActivityManager::class.java)
            val exits = manager.getHistoricalProcessExitReasons(activity.packageName, 0, 5)
            if (exits.isEmpty()) {
                append(logFile, "Historial de salida del proceso: Android no reporta salidas anteriores")
                return
            }

            for (exit in exits) {
                append(
                    logFile,
                    "Salida previa Android: proceso=${exit.processName}; " +
                        "motivo=${ApplicationExitInfo.reasonToString(exit.reason)} (${exit.reason}); " +
                        "estado=${exit.status}; importancia=${exit.importance}; " +
                        "fechaMs=${exit.timestamp}; PSS=${exit.pss}; RSS=${exit.rss}; " +
                        "detalle=${exit.description ?: "sin detalle"}"
                )
            }
        } catch (error: Exception) {
            append(logFile, "No se pudo leer el historial de salida: ${error.javaClass.simpleName}: ${error.message}")
        }
    }

    private fun shareReport(activity: Activity, file: File) {
        val report = if (file.exists()) file.readText() else ""
        val intent = Intent(Intent.ACTION_SEND)
        intent.type = "text/plain"
        intent.putExtra(Intent.EXTRA_SUBJECT, "Informe de diagnóstico - Bounce Tales")
        intent.putExtra(Intent.EXTRA_TEXT, report.ifBlank { "No hay datos de diagnóstico guardados." })
        activity.startActivity(Intent.createChooser(intent, "Compartir informe de Bounce Tales"))
    }

    private fun append(file: File, message: String) {
        synchronized(lock) {
            try {
                file.appendText("[${timestamp()}] $message\n")
                if (file.length() > MAX_LOG_BYTES) {
                    val tail = file.readText().takeLast(MAX_LOG_BYTES / 2)
                    file.writeText("... informe recortado ...\n$tail")
                }
            } catch (error: Exception) {
                Log.e(TAG, "Could not persist diagnostic log", error)
            }
        }
        Log.i(TAG, message)
    }

    private fun timestamp(): String =
        SimpleDateFormat("yyyy-MM-dd HH:mm:ss.SSS Z", Locale.US).format(Date())
}
