package com.clawd.pet

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.res.Configuration
import android.graphics.drawable.Icon
import android.media.AudioManager
import android.os.BatteryManager
import android.os.Build
import android.os.Handler
import android.os.IBinder
import android.os.Looper
import android.os.PowerManager
import com.clawd.pet.rust.ReactionEvent
import java.util.Calendar

class PetService : Service() {

    companion object {
        const val ACTION_STOP = "com.clawd.pet.STOP"
        const val ACTION_APPLY = "com.clawd.pet.APPLY"
        const val ACTION_RESET_POS = "com.clawd.pet.RESET_POS"
        const val ACTION_HIDE = "com.clawd.pet.HIDE"
        const val ACTION_SHOW = "com.clawd.pet.SHOW"
        const val ACTION_REACT_NOTIFICATION = "com.clawd.pet.REACT_NOTIFICATION"
        private const val CHANNEL_ID = "pet"
        private const val NOTIF_ID = 1

        @Volatile
        var running = false
            private set

        @Volatile
        var petHidden = false
            private set

        /** Подписчик из Activity: обновляет экран после действий из шторки. */
        @Volatile
        var stateListener: (() -> Unit)? = null
    }

    private lateinit var prefs: Prefs
    private val handler = Handler(Looper.getMainLooper())
    private var overlay: PetOverlay? = null
    private var screenOn = true
    private var batteryLow = false
    private var lastBatteryPercent = -1
    private var batteryBaselineSet = false
    private var userHidden = false
    private var musicActive = false
    private val audioManager: AudioManager? by lazy {
        getSystemService(AUDIO_SERVICE) as? AudioManager
    }

    /**
     * Реакция на музыку: лёгкий опрос isMusicActive (1 р/с, только пока включён танец).
     * Танцует под любой активный MEDIA-стрим (Spotify, YouTube Music и пр.),
     * системные звуки и звонки игнорируются.
     */
    private val musicCheck: Runnable = Runnable {
        if (!prefs.dance || userHidden) {
            // Перепостим: иначе цепочка умирает навсегда, если танец
            // выключат/включили «мимо» APPLY/SHOW, и опрос не возобновится.
            handler.postDelayed(musicCheck, 1000L)
            return@Runnable
        }
        val active = try {
            audioManager?.isMusicActive ?: false
        } catch (_: Exception) {
            false
        }
        if (active != musicActive) {
            musicActive = active
            overlay?.setDance(active)
        }
        handler.postDelayed(musicCheck, 1000L)
    }

    private fun startMusicCheck() {
        handler.removeCallbacks(musicCheck)
        if (prefs.dance) {
            handler.post(musicCheck)
        } else {
            musicActive = false
            overlay?.setDance(false)
        }
    }

    /** Проверка состояния тамагочи: питомец в оверлее жалуется, если всё плохо. */
    private val tgCheck: Runnable = Runnable {
        Tg.applyDecay(prefs)
        if (prefs.tgAlive && !userHidden && prefs.phrases) {
            // Гейт «жаловаться» (худший стат + шанс) и выбор фразы — в Rust.
            val text = RustCore.carePhrase(
                prefs.lang, Tg.worst(prefs), prefs.tgAlive, System.nanoTime(),
            )
            if (text != null) overlay?.speakText(text, 3200L)
        }
        handler.postDelayed(tgCheck, 60_000L)
    }

    /** Раз в полчаса — заботливое напоминание (попить воды, разомнуться). */
    private val remindCheck: Runnable = Runnable {
        if (prefs.phrases && !userHidden && screenOn) {
            val text = RustCore.remindPhrase(prefs.lang, System.nanoTime())
            if (text != null) overlay?.speakText(text, 4000L)
        }
        handler.postDelayed(remindCheck, 30L * 60_000L)
    }

    private var sensorManager: android.hardware.SensorManager? = null

    private val shakeListener = object : android.hardware.SensorEventListener {
        private var last = 0L

        override fun onSensorChanged(event: android.hardware.SensorEvent) {
            val v = event.values
            val mag = kotlin.math.sqrt((v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).toDouble()).toFloat()
            if (mag > 28f) {
                val now = android.os.SystemClock.elapsedRealtime()
                if (now - last > 2500L) {
                    last = now
                    overlay?.reactTo(ReactionEvent.SHAKE)
                }
            }
        }

        override fun onAccuracyChanged(sensor: android.hardware.Sensor?, accuracy: Int) {}
    }

    private val receiver = object : BroadcastReceiver() {
        override fun onReceive(ctx: Context, intent: Intent) {
            when (intent.action) {
                Intent.ACTION_SCREEN_OFF -> {
                    overlay?.screenActive = false
                    if (prefs.alwaysVisible) return
                    // При включённом alwaysVisible оверлей живёт и на выключенном
                    // экране, поэтому здесь только гасим анимации.
                    if (isScreenInteractive()) return
                    screenOn = false
                    overlay?.hide()
                }
                Intent.ACTION_SCREEN_ON -> {
                    screenOn = true
                    overlay?.screenActive = true
                    maybeShow()
                    if (prefs.timeGreet) {
                        val hour = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
                        when (hour) {
                            in 5..11 -> overlay?.reactTo(ReactionEvent.MORNING)
                            in 22..23, in 0..4 -> overlay?.reactTo(ReactionEvent.NIGHT)
                            else -> Unit
                        }
                    }
                }
                Intent.ACTION_BATTERY_LOW -> {
                    batteryLow = true
                    overlay?.hide()
                }
                Intent.ACTION_BATTERY_OKAY -> {
                    batteryLow = false
                    maybeShow()
                }
                Intent.ACTION_POWER_CONNECTED -> {
                    if (prefs.reactPlug) overlay?.reactTo(ReactionEvent.POWER_CONNECTED)
                }
                Intent.ACTION_HEADSET_PLUG -> {
                    if (prefs.reactHeadset && intent.getIntExtra("state", 0) == 1) {
                        overlay?.reactTo(ReactionEvent.HEADSET_PLUG)
                    }
                }
                Intent.ACTION_BATTERY_CHANGED -> {
                    val level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
                    val scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, -1)
                    val pct = if (level >= 0 && scale > 0) level * 100 / scale else -1
                    if (pct >= 0) {
                        if (!batteryBaselineSet) {
                            lastBatteryPercent = pct
                            batteryBaselineSet = true
                        } else {
                            val prev = lastBatteryPercent
                            lastBatteryPercent = pct
                            if (prev in 0..99 && pct == 100 && prefs.reactPlug) {
                                overlay?.reactTo(ReactionEvent.BATTERY_FULL)
                            }
                        }
                    }
                }
                Intent.ACTION_USER_PRESENT -> overlay?.reactTo(ReactionEvent.USER_UNLOCK)
            }
        }
    }

    private fun isScreenInteractive(): Boolean {
        val pm = getSystemService(POWER_SERVICE) as? PowerManager
        return pm?.isInteractive ?: true
    }

    /** -1, если уровень недоступен: getIntProperty возвращает 0/минус при ошибке. */
    private fun readBatteryPercent(): Int {
        val bm = getSystemService(BATTERY_SERVICE) as? BatteryManager ?: return -1
        val pct = bm.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
        return if (pct in 0..100) pct else {
            val i = try {
                registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
            } catch (_: Exception) {
                null
            }
            val level = i?.getIntExtra(BatteryManager.EXTRA_LEVEL, -1) ?: -1
            val scale = i?.getIntExtra(BatteryManager.EXTRA_SCALE, -1) ?: -1
            if (level >= 0 && scale > 0) level * 100 / scale else -1
        }
    }

    private val screenCheck: Runnable = Runnable {
        val interactive = isScreenInteractive()
        overlay?.screenActive = interactive
        val visible = prefs.alwaysVisible || interactive
        if (!visible && screenOn) {
            screenOn = false
            overlay?.screenActive = false
            overlay?.hide()
        } else if (visible && !screenOn) {
            screenOn = true
            overlay?.screenActive = true
            maybeShow()
        }
        handler.postDelayed(screenCheck, 1500L)
    }

    override fun onCreate() {
        super.onCreate()
        running = true
        prefs = Prefs(this)
        screenOn = prefs.alwaysVisible || isScreenInteractive()
        val initialBattery = readBatteryPercent()
        batteryLow = initialBattery in 0..15
        lastBatteryPercent = initialBattery
        batteryBaselineSet = initialBattery >= 0
        @Suppress("DEPRECATION")
        if (Build.VERSION.SDK_INT >= 29) {
            startForeground(
                NOTIF_ID,
                buildNotification(),
                android.content.pm.ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE,
            )
        } else {
            startForeground(NOTIF_ID, buildNotification())
        }
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_SCREEN_ON)
            addAction(Intent.ACTION_BATTERY_LOW)
            addAction(Intent.ACTION_BATTERY_OKAY)
            addAction(Intent.ACTION_BATTERY_CHANGED)
            addAction(Intent.ACTION_POWER_CONNECTED)
            addAction(Intent.ACTION_HEADSET_PLUG)
            addAction(Intent.ACTION_USER_PRESENT)
        }
        try {
            if (Build.VERSION.SDK_INT >= 33) {
                registerReceiver(receiver, filter, Context.RECEIVER_NOT_EXPORTED)
            } else {
                registerReceiver(receiver, filter)
            }
        } catch (_: Exception) {
        }
        overlay = PetOverlay(this, prefs)
        overlay?.screenActive = isScreenInteractive()
        maybeShow()
        startMusicCheck()
        handler.postDelayed(screenCheck, 1500L)
        handler.post(tgCheck)
        handler.postDelayed(remindCheck, 30L * 60_000L)
        sensorManager = getSystemService(SENSOR_SERVICE) as? android.hardware.SensorManager
        val accel = sensorManager?.getDefaultSensor(android.hardware.Sensor.TYPE_ACCELEROMETER)
        if (accel != null) {
            sensorManager?.registerListener(
                shakeListener, accel, android.hardware.SensorManager.SENSOR_DELAY_NORMAL, handler,
            )
        }
    }

    private fun maybeShow() {
        if (screenOn && !batteryLow && !userHidden) {
            overlay?.show()
            overlay?.setDance(musicActive && prefs.dance)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                prefs.petWanted = false
                overlay?.hide()
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_APPLY -> {
                prefs.petWanted = true
                overlay?.applyConfig()
                startMusicCheck()
                // Язык и тексты шторки могли измениться вместе с настройками.
                refreshNotification()
            }
            ACTION_RESET_POS -> {
                prefs.petWanted = true
                overlay?.resetPosition()
                if (!userHidden) maybeShow()
            }
            ACTION_HIDE -> {
                userHidden = true
                petHidden = true
                overlay?.hide()
                refreshNotification()
                notifyState()
            }
            ACTION_SHOW -> {
                prefs.petWanted = true
                userHidden = false
                petHidden = false
                maybeShow()
                startMusicCheck()
                refreshNotification()
                notifyState()
            }
            ACTION_REACT_NOTIFICATION -> {
                if (prefs.reactNotifications) {
                    overlay?.reactTo(ReactionEvent.NOTIFICATION_POSTED)
                }
            }
        }
        // intent == null (sticky-перезапуск после убийства ОС):
        // оверлей нужно вернуть, а не молча держать иконку.
        if (intent == null) maybeShow()
        return START_STICKY
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        overlay?.onDisplayChanged()
    }

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        overlay = null
        sensorManager?.unregisterListener(shakeListener)
        overlay?.hide()
        try {
            unregisterReceiver(receiver)
        } catch (_: Exception) {
        }
        running = false
        petHidden = false
        notifyState()
        super.onDestroy()
    }

    private fun notifyState() {
        stateListener?.invoke()
    }

    private fun buildNotification(): Notification {
        val nm = getSystemService(NOTIFICATION_SERVICE) as? NotificationManager
            ?: throw IllegalStateException("NotificationManager unavailable")
        nm.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, "Clawd", NotificationManager.IMPORTANCE_MIN),
        )
        val t = I18n.t(prefs.lang)
        val open = PendingIntent.getActivity(
            this, 0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE,
        )
        // FLAG_UPDATE_CURRENT обязателен: requestCode один, а action меняется —
        // без него система возвращает закэшированный первый PendingIntent
        val stop = PendingIntent.getService(
            this, 1,
            Intent(this, PetService::class.java).setAction(ACTION_STOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        val toggle = if (userHidden) {
            PendingIntent.getService(
                this, 2,
                Intent(this, PetService::class.java).setAction(ACTION_SHOW),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        } else {
            PendingIntent.getService(
                this, 2,
                Intent(this, PetService::class.java).setAction(ACTION_HIDE),
                PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
            )
        }
        // Fallback вместо `as String`: если в какой-то локали не хватает ключа,
        // уведомление должно покаяться на запасном языке, а не уронить onCreate.
        fun tr(key: String): String = (t[key] as? String) ?: (I18n.t("ru")[key] as? String) ?: key
        val toggleLabel = if (userHidden) tr("show") else tr("hide")
        val builder = Notification.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_pet_notif)
            .setContentTitle("Clawd")
            .setContentText(if (userHidden) tr("paused") else tr("running"))
            .setContentIntent(open)
            .setOngoing(true)
            .addAction(
                Notification.Action.Builder(
                    Icon.createWithResource(this, R.drawable.ic_pet_notif),
                    toggleLabel,
                    toggle,
                ).build(),
            )
            .addAction(
                Notification.Action.Builder(
                    Icon.createWithResource(this, R.drawable.ic_pet_notif),
                    tr("stop"),
                    stop,
                ).build(),
            )
        if (userHidden) {
            builder.setOngoing(false)
        }
        return builder.build()
    }

    private fun refreshNotification() {
        try {
            val nm = getSystemService(NOTIFICATION_SERVICE) as? NotificationManager
            nm?.notify(NOTIF_ID, buildNotification())
        } catch (_: Exception) {
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null
}
