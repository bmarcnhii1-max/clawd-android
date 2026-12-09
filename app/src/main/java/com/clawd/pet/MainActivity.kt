package com.clawd.pet

import android.Manifest
import android.annotation.SuppressLint
import android.app.Activity
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.graphics.drawable.GradientDrawable
import android.widget.Button
import android.widget.LinearLayout
import android.widget.RadioButton
import android.widget.RadioGroup
import android.widget.Switch
import android.widget.TextView
import android.widget.Toast

class MainActivity : Activity() {

    private lateinit var prefs: Prefs
    private var lang = "ru"

    private lateinit var tvSubtitle: TextView
    private lateinit var tvStatus: TextView
    private lateinit var tvLanguage: TextView
    private lateinit var tvSize: TextView
    private lateinit var tvSleep: TextView
    private lateinit var tvTips: TextView
    private lateinit var tvNoNet: TextView
    private lateinit var preview: PetPreviewView
    private lateinit var rgLang: RadioGroup
    private lateinit var rbRu: RadioButton
    private lateinit var rbEn: RadioButton
    private lateinit var rgSize: RadioGroup
    private lateinit var rbSize0: RadioButton
    private lateinit var rbSize1: RadioButton
    private lateinit var rbSize2: RadioButton
    private lateinit var rbSize3: RadioButton
    private lateinit var rgSleep: RadioGroup
    private lateinit var rbSleep1: RadioButton
    private lateinit var rbSleep3: RadioButton
    private lateinit var rbSleep10: RadioButton
    private lateinit var rbSleepNever: RadioButton
    private lateinit var tvSecLook: TextView
    private lateinit var tvSecBehavior: TextView
    private lateinit var tvSecSystem: TextView
    private lateinit var secLookBody: View
    private lateinit var secBehaviorBody: View
    private lateinit var secSystemBody: View
    private lateinit var colorList: LinearLayout
    private var lookOpen = true
    private var behaviorOpen = false
    private var systemOpen = false
    private lateinit var swWander: Switch
    private lateinit var swPhrases: Switch
    private lateinit var swGravity: Switch
    private lateinit var swDance: Switch
    private lateinit var swSounds: Switch
    private lateinit var swReactPlug: Switch
    private lateinit var swReactHeadset: Switch
    private lateinit var swTimeGreet: Switch
    private lateinit var swReactNotif: Switch
    private lateinit var btnOverlay: Button
    private lateinit var btnBattery: Button
    private lateinit var btnTamagotchi: Button
    private lateinit var btnResetPos: Button
    private lateinit var btnHide: Button
    private lateinit var btnStart: Button
    private lateinit var btnStop: Button
    private lateinit var btnShare: Button
    private lateinit var btnWallpaper: Button
    private lateinit var tvHint: TextView

    private var suppressListeners = false
    private var lastIconColor = -1

    private fun t() = I18n.t(lang)
    private fun tr(key: String): String = I18n.str(lang, key)

    private fun jsonEscape(s: String): String = s.replace("\\", "\\\\").replace("\"", "\\\"")

    override fun onSaveInstanceState(outState: Bundle) {
        super.onSaveInstanceState(outState)
        outState.putBoolean("secLook", lookOpen)
        outState.putBoolean("secBehavior", behaviorOpen)
        outState.putBoolean("secSystem", systemOpen)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContentView(R.layout.activity_main)
        prefs = Prefs(this)
        lang = prefs.lang
        if (savedInstanceState != null) {
            lookOpen = savedInstanceState.getBoolean("secLook", true)
            behaviorOpen = savedInstanceState.getBoolean("secBehavior", false)
            systemOpen = savedInstanceState.getBoolean("secSystem", false)
        }
        bindViews()
        populate()
        applyTexts()
        listeners()
        // После переустановки/очистки лаунчера активная иконка может не совпадать
        // с сохранённым окрасом — синхронизируем при каждом запуске.
        applyPetIcon(prefs.color)
    }

    private fun bindViews() {
        tvSubtitle = findViewById(R.id.tvSubtitle)
        tvStatus = findViewById(R.id.tvStatus)
        tvLanguage = findViewById(R.id.tvLanguage)
        tvSize = findViewById(R.id.tvSize)
        tvSleep = findViewById(R.id.tvSleep)
        tvTips = findViewById(R.id.tvTips)
        tvNoNet = findViewById(R.id.tvNoNet)
        preview = findViewById(R.id.preview)
        rgLang = findViewById(R.id.rgLang)
        rbRu = findViewById(R.id.rbRu)
        rbEn = findViewById(R.id.rbEn)
        rgSize = findViewById(R.id.rgSize)
        rbSize0 = findViewById(R.id.rbSize0)
        rbSize1 = findViewById(R.id.rbSize1)
        rbSize2 = findViewById(R.id.rbSize2)
        rbSize3 = findViewById(R.id.rbSize3)
        rgSleep = findViewById(R.id.rgSleep)
        rbSleep1 = findViewById(R.id.rbSleep1)
        rbSleep3 = findViewById(R.id.rbSleep3)
        rbSleep10 = findViewById(R.id.rbSleep10)
        rbSleepNever = findViewById(R.id.rbSleepNever)
        tvSecLook = findViewById(R.id.tvSecLook)
        tvSecBehavior = findViewById(R.id.tvSecBehavior)
        tvSecSystem = findViewById(R.id.tvSecSystem)
        secLookBody = findViewById(R.id.secLookBody)
        secBehaviorBody = findViewById(R.id.secBehaviorBody)
        secSystemBody = findViewById(R.id.secSystemBody)
        colorList = findViewById(R.id.colorList)
        swWander = findViewById(R.id.swWander)
        swPhrases = findViewById(R.id.swPhrases)
        swGravity = findViewById(R.id.swGravity)
        swDance = findViewById(R.id.swDance)
        swSounds = findViewById(R.id.swSounds)
        swReactPlug = findViewById(R.id.swReactPlug)
        swReactHeadset = findViewById(R.id.swReactHeadset)
        swTimeGreet = findViewById(R.id.swTimeGreet)
        swReactNotif = findViewById(R.id.swReactNotif)
        btnOverlay = findViewById(R.id.btnOverlay)
        btnBattery = findViewById(R.id.btnBattery)
        btnTamagotchi = findViewById(R.id.btnTamagotchi)
        btnResetPos = findViewById(R.id.btnResetPos)
        btnHide = findViewById(R.id.btnHide)
        btnStart = findViewById(R.id.btnStart)
        btnStop = findViewById(R.id.btnStop)
        btnShare = findViewById(R.id.btnShare)
        btnWallpaper = findViewById(R.id.btnWallpaper)
        tvHint = findViewById(R.id.tvHint)
    }

    private fun populate() {
        suppressListeners = true
        if (lang == "en") rbEn.isChecked = true else rbRu.isChecked = true
        when (prefs.size) {
            0 -> rbSize0.isChecked = true
            2 -> rbSize2.isChecked = true
            3 -> rbSize3.isChecked = true
            else -> rbSize1.isChecked = true
        }
        when (prefs.sleepSeconds) {
            60 -> rbSleep1.isChecked = true
            600 -> rbSleep10.isChecked = true
            0 -> rbSleepNever.isChecked = true
            else -> rbSleep3.isChecked = true
        }
        swWander.isChecked = prefs.wander
        swPhrases.isChecked = prefs.phrases
        swGravity.isChecked = prefs.gravity
        swDance.isChecked = prefs.dance
        swSounds.isChecked = prefs.sounds
        swReactPlug.isChecked = prefs.reactPlug
        swReactHeadset.isChecked = prefs.reactHeadset
        swTimeGreet.isChecked = prefs.timeGreet
        swReactNotif.isChecked = prefs.reactNotifications && isNotificationListenerEnabled()
        suppressListeners = false
    }

    private fun applyTexts() {
        val prev = suppressListeners
        suppressListeners = true
        tvSubtitle.text = tr("subtitle")
        tvLanguage.text = tr("language")
        tvSize.text = tr("size")
        tvSleep.text = tr("sleep")
        tvTips.text = tr("tips")
        tvNoNet.text = tr("no_internet")
        rbRu.text = tr("language_ru")
        rbEn.text = tr("language_en")
        rbSleep1.text = tr("sleep_1m")
        rbSleep3.text = tr("sleep_3m")
        rbSleep10.text = tr("sleep_10m")
        rbSleepNever.text = tr("sleep_never")
        val sizes = I18n.list(lang, "sizes").ifEmpty { listOf("XS", "S", "M", "L") }
        rbSize0.text = sizes.getOrElse(0) { "XS" }
        rbSize1.text = sizes.getOrElse(1) { "S" }
        rbSize2.text = sizes.getOrElse(2) { "M" }
        rbSize3.text = sizes.getOrElse(3) { "L" }
        swWander.text = tr("wander")
        swPhrases.text = tr("phrases")
        swGravity.text = tr("gravity")
        swDance.text = tr("dance")
        swSounds.text = tr("sounds")
        swReactPlug.text = tr("react_plug")
        swReactHeadset.text = tr("react_headset")
        swTimeGreet.text = tr("time_greet")
        swReactNotif.text = tr("react_notif")
        swReactNotif.isChecked = prefs.reactNotifications && isNotificationListenerEnabled()
        btnStart.text = tr("start")
        btnStop.text = tr("stop")
        btnShare.text = tr("share")
        btnWallpaper.text = tr("wallpaper")
        btnTamagotchi.text = tr("tamagotchi")
        btnResetPos.text = tr("reset_pos")
        btnHide.text = if (PetService.petHidden) tr("show") else tr("hide")
        tvHint.text = tr("hint")
        val isRunning = PetService.running && !PetService.petHidden
        tvStatus.text = if (isRunning) tr("status_running") else tr("status_stopped")
        tvStatus.setTextColor(
            if (isRunning) 0xFF7FD1A8.toInt() else 0xFF9AA0A6.toInt(),
        )
        preview.setRunning(isRunning)
        preview.setPet(prefs.color, prefs.size)
        drawSections()
        renderColorList()
        suppressListeners = prev

        val pm = getSystemService(POWER_SERVICE) as? PowerManager
            ?: run {
                btnOverlay.text = tr("overlay_needed")
                btnBattery.text = tr("battery_needed")
                return
            }
        if (Settings.canDrawOverlays(this)) {
            btnOverlay.text = tr("overlay_ok")
        } else {
            btnOverlay.text = tr("overlay_needed")
        }
        if (pm.isIgnoringBatteryOptimizations(packageName)) {
            btnBattery.text = tr("battery_ok")
        } else {
            btnBattery.text = tr("battery_needed")
        }
    }

    /** Заголовки секций со стрелками + видимость тел. */
    private fun drawSections() {
        tvSecLook.text = "${tr("sec_look")}  ${if (lookOpen) "▾" else "▸"}"
        tvSecBehavior.text = "${tr("sec_behavior")}  ${if (behaviorOpen) "▾" else "▸"}"
        tvSecSystem.text = "${tr("sec_system")}  ${if (systemOpen) "▾" else "▸"}"
        secLookBody.visibility = if (lookOpen) View.VISIBLE else View.GONE
        secBehaviorBody.visibility = if (behaviorOpen) View.VISIBLE else View.GONE
        secSystemBody.visibility = if (systemOpen) View.VISIBLE else View.GONE
    }

    /** Инлайн-список окрасов вместо спиннера: точка + название + выбор. */
    private fun renderColorList() {
        val names = I18n.list(lang, "colors")
        val selected = Math.floorMod(prefs.color, RustCore.spriteCount())
        colorList.removeAllViews()
        val d = resources.displayMetrics.density
        for (i in 0 until RustCore.spriteCount()) {
            val row = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                gravity = Gravity.CENTER_VERTICAL
                setPadding((8 * d).toInt(), (10 * d).toInt(), (8 * d).toInt(), (10 * d).toInt())
                isClickable = true
                isFocusable = true
                setBackgroundResource(android.R.drawable.list_selector_background)
            }
            val dot = View(this).apply {
                background = GradientDrawable().apply {
                    shape = GradientDrawable.OVAL
                    setColor(RustCore.spriteBodyColor(i))
                }
                layoutParams = LinearLayout.LayoutParams((18 * d).toInt(), (18 * d).toInt())
            }
            val label = TextView(this).apply {
                text = names.getOrElse(i) { RustCore.spriteName(i) }
                textSize = 13f
                setTextColor(resources.getColor(R.color.text, theme))
                layoutParams = LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply {
                    marginStart = (10 * d).toInt()
                }
            }
            val mark = TextView(this).apply {
                text = if (i == selected) "●" else ""
                textSize = 14f
                setTextColor(resources.getColor(R.color.accent, theme))
            }
            row.addView(dot)
            row.addView(label)
            row.addView(mark)
            row.setOnClickListener {
                prefs.color = i
                applyPetIcon(i)
                applyTexts()
                syncService()
            }
            colorList.addView(row)
        }
    }

    private fun listeners() {
        tvSecLook.setOnClickListener { lookOpen = !lookOpen; drawSections() }
        tvSecBehavior.setOnClickListener { behaviorOpen = !behaviorOpen; drawSections() }
        tvSecSystem.setOnClickListener { systemOpen = !systemOpen; drawSections() }
        rgLang.setOnCheckedChangeListener { _, checkedId ->
            if (suppressListeners) return@setOnCheckedChangeListener
            lang = if (checkedId == R.id.rbEn) "en" else "ru"
            prefs.lang = lang
            applyTexts()
            syncService()
        }
        rgSize.setOnCheckedChangeListener { _, checkedId ->
            if (suppressListeners) return@setOnCheckedChangeListener
            prefs.size = when (checkedId) {
                R.id.rbSize0 -> 0
                R.id.rbSize2 -> 2
                R.id.rbSize3 -> 3
                else -> 1
            }
            applyTexts()
            syncService()
        }
        rgSleep.setOnCheckedChangeListener { _, checkedId ->
            if (suppressListeners) return@setOnCheckedChangeListener
            prefs.sleepSeconds = when (checkedId) {
                R.id.rbSleep1 -> 60
                R.id.rbSleep10 -> 600
                R.id.rbSleepNever -> 0
                else -> 180
            }
            syncService()
        }
        swWander.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.wander = v; syncService() } }
        swPhrases.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.phrases = v; syncService() } }
        swGravity.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.gravity = v; syncService() } }
        swDance.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.dance = v; syncService() } }
        swSounds.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.sounds = v; syncService() } }
        swReactPlug.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.reactPlug = v; syncService() } }
        swReactHeadset.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.reactHeadset = v; syncService() } }
        swTimeGreet.setOnCheckedChangeListener { _, v -> if (!suppressListeners) { prefs.timeGreet = v; syncService() } }
        swReactNotif.setOnCheckedChangeListener { _, v ->
            if (!suppressListeners) {
                prefs.reactNotifications = v
                if (v && !isNotificationListenerEnabled()) {
                    suppressListeners = true
                    swReactNotif.isChecked = false
                    suppressListeners = false
                    try {
                        startActivity(Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS))
                    } catch (_: Exception) {
                    }
                }
                syncService()
            }
        }

        btnTamagotchi.setOnClickListener {
            startActivity(Intent(this, TamagotchiActivity::class.java))
        }
        btnOverlay.setOnClickListener {            if (!Settings.canDrawOverlays(this)) {
                try {
                    startActivity(
                        Intent(
                            Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
                            Uri.parse("package:$packageName"),
                        ),
                    )
                } catch (_: Exception) {
                    Toast.makeText(this, "No overlay settings", Toast.LENGTH_SHORT).show()
                }
            }
        }
        btnBattery.setOnClickListener { askBattery() }
        btnResetPos.setOnClickListener { resetPosition() }
        btnHide.setOnClickListener { toggleHide() }
        btnStart.setOnClickListener { startPet() }
        btnStop.setOnClickListener { stopPet() }
        btnShare.setOnClickListener { shareSettings() }
        btnWallpaper.setOnClickListener { matchWallpaper() }
    }

    private fun resetPosition() {
        prefs.posX = Int.MIN_VALUE
        prefs.posY = Int.MIN_VALUE
        sendToService(PetService.ACTION_RESET_POS)
        Toast.makeText(this, tr("reset_done"), Toast.LENGTH_SHORT).show()
    }

    private fun toggleHide() {
        if (!PetService.running) {
            Toast.makeText(this, tr("status_stopped"), Toast.LENGTH_SHORT).show()
            return
        }
        val action = if (PetService.petHidden) PetService.ACTION_SHOW else PetService.ACTION_HIDE
        sendToService(action)
        // Состояние придёт из сервиса через stateListener: статическое поле
        // обновится не в момент startService, а после обработки команды.
    }

    private fun sendToService(action: String) {
        if (!PetService.running) return
        val intent = Intent(this, PetService::class.java).setAction(action)
        try {
            startService(intent)
        } catch (_: Exception) {
            try {
                startForegroundService(intent)
            } catch (_: Exception) {
            }
        }
    }

    @SuppressLint("BatteryLife")
    private fun askBattery() {
        val pm = getSystemService(POWER_SERVICE) as? PowerManager ?: return
        if (pm.isIgnoringBatteryOptimizations(packageName)) return
        try {
            startActivity(
                Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS)
                    .setData(Uri.parse("package:$packageName")),
            )
        } catch (_: Exception) {
            try {
                startActivity(Intent(Settings.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS))
            } catch (_: Exception) {
            }
        }
    }

    private fun startPet() {
        if (!Settings.canDrawOverlays(this)) {
            applyTexts()
            btnOverlay.performClick()
            return
        }
        if (Build.VERSION.SDK_INT >= 33 &&
            checkSelfPermission(Manifest.permission.POST_NOTIFICATIONS) != PackageManager.PERMISSION_GRANTED
        ) {
            requestPermissions(arrayOf(Manifest.permission.POST_NOTIFICATIONS), 1)
            return // дождёмся результата, иначе finish() оборвёт диалог
        }
        launchPetService()
    }

    override fun onRequestPermissionsResult(requestCode: Int, permissions: Array<out String>, grantResults: IntArray) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        // Отказ в уведомлениях не мешает foreground-сервису: он просто
        // не покажет уведомление в шторке, поэтому запускаем в любом случае.
        if (requestCode == 1) launchPetService()
    }

    private fun launchPetService() {
        // Один вызов с action SHOW, а не старт + второй sendToService:
        // ранняя смена running в onCreate гоняла и SHOW терялся,
        // если сервис ещё не поднялся.
        prefs.petWanted = true
        val intent = Intent(this, PetService::class.java)
            .setAction(PetService.ACTION_SHOW)
        try {
            startForegroundService(intent)
        } catch (_: Exception) {
            try {
                startService(intent)
            } catch (_: Exception) {
            }
        }
        Toast.makeText(this, tr("started"), Toast.LENGTH_SHORT).show()
        finish()
    }

    private fun stopPet() {
        prefs.petWanted = false
        if (!PetService.running) {
            Toast.makeText(this, tr("status_stopped"), Toast.LENGTH_SHORT).show()
            return
        }
        sendToService(PetService.ACTION_STOP)
        Toast.makeText(this, tr("paused"), Toast.LENGTH_SHORT).show()
    }

    /** Экспорт всех настроек и позиции одной строкой JSON через системный share. */
    private fun shareSettings() {
        val pos = if (prefs.positionSaved()) ",\"posX\":${prefs.posX},\"posY\":${prefs.posY}" else ""
        val json = "{\"lang\":\"${jsonEscape(prefs.lang)}\",\"size\":${prefs.size},\"color\":${prefs.color}" +
            ",\"wander\":${prefs.wander},\"phrases\":${prefs.phrases},\"gravity\":${prefs.gravity}" +
            ",\"dance\":${prefs.dance},\"sounds\":${prefs.sounds},\"sleepSeconds\":${prefs.sleepSeconds}" +
            ",\"reactPlug\":${prefs.reactPlug},\"reactHeadset\":${prefs.reactHeadset}" +
            ",\"timeGreet\":${prefs.timeGreet},\"reactNotifications\":${prefs.reactNotifications}$pos}"
        val send = Intent(Intent.ACTION_SEND).apply {
            type = "text/plain"
            putExtra(Intent.EXTRA_TEXT, "Clawd settings: $json")
        }
        try {
            startActivity(Intent.createChooser(send, "Share settings"))
        } catch (_: Exception) {
        }
    }

    /** Разовый подбор окраса под доминирующий цвет обоев. */
    private fun matchWallpaper() {
        if (!btnWallpaper.isEnabled) return
        btnWallpaper.isEnabled = false
        // На API < 31 обои декодируются в битмап — это нельзя делать в UI-потоке.
        // В поток уносим только applicationContext, а не всю Activity.
        val appCtx = applicationContext
        Thread {
            val idx = WallpaperPalette.matchColorIndex(appCtx)
            runOnUiThread {
                if (isFinishing || isDestroyed) return@runOnUiThread
                btnWallpaper.isEnabled = true
                if (idx == null) {
                    Toast.makeText(this, tr("wallpaper_fail"), Toast.LENGTH_SHORT).show()
                    return@runOnUiThread
                }
                prefs.color = idx
                applyPetIcon(idx)
                applyTexts()
                syncService()
                Toast.makeText(this, tr("wallpaper_done"), Toast.LENGTH_SHORT).show()
            }
        }.start()
    }

    private fun isNotificationListenerEnabled(): Boolean {
        val enabled = try {
            Settings.Secure.getString(contentResolver, "enabled_notification_listeners")
        } catch (_: Exception) {
            null
        } ?: return false
        return enabled.split(':').any { it.substringBefore('/') == packageName }
    }

    private fun syncService() {
        sendToService(PetService.ACTION_APPLY)
        // Виджет показывает цвет/язык: раньше он обновлялся только по таймеру 30 мин.
        PetWidgetProvider.refresh(this)
    }

    /** Иконка лаунчера — питомец в выбранном окрасе. */
    private fun applyPetIcon(index: Int) {
        val want = Math.floorMod(index, RustCore.spriteCount())
        if (lastIconColor == want) return
        lastIconColor = want
        for (i in 0 until RustCore.spriteCount()) {
            val name = ComponentName(this, "com.clawd.pet.LauncherIcon$i")
            val state = if (i == want) {
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED
            } else {
                PackageManager.COMPONENT_ENABLED_STATE_DISABLED
            }
            try {
                if (packageManager.getComponentEnabledSetting(name) == state) continue
                packageManager.setComponentEnabledSetting(
                    name, state, PackageManager.DONT_KILL_APP,
                )
            } catch (_: Exception) {
            }
        }
    }
    override fun onStart() {
        super.onStart()
        // Сервис живёт в том же процессе: после действий из шторки
        // (скрыть/показать/остановить) экран обновляется сам.
        PetService.stateListener = { applyTexts() }
    }

    override fun onStop() {
        super.onStop()
        PetService.stateListener = null
    }

    override fun onResume() {
        super.onResume()
        applyTexts()
    }
}
