package com.clawd.pet

import android.annotation.SuppressLint
import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RectF
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.PowerManager
import android.os.SystemClock
import android.text.TextPaint
import android.text.TextUtils
import android.view.Choreographer
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import com.clawd.pet.rust.AnimatorHandle
import com.clawd.pet.rust.BodyParams
import com.clawd.pet.rust.BrainCommand
import com.clawd.pet.rust.BrainConfig
import com.clawd.pet.rust.BrainHandle
import com.clawd.pet.rust.BrainSnapshot
import com.clawd.pet.rust.BrainState
import com.clawd.pet.rust.Clip
import com.clawd.pet.rust.Metrics
import com.clawd.pet.rust.ParticleView
import com.clawd.pet.rust.ReactionEvent
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

/**
 * Оверлей питомца: окна, ввод и отрисовка.
 * Вся симуляция (состояния, физика, частицы, мозг) живёт в Rust (overlay_brain);
 * здесь остаются только Android-окна, Choreographer-цикл и Canvas-вывод.
 */
class PetOverlay(private val context: Context, private val prefs: Prefs) {

    private companion object {
        const val BUBBLE_MS = 2600L
        const val PET_HOLD_MS = 450L
        const val FLEE_HIDE_MS = 20000L
    }

    private val wm = context.getSystemService(Context.WINDOW_SERVICE) as? WindowManager
        ?: throw IllegalStateException("WindowManager unavailable")
    private val dm = context.resources.displayMetrics
    private var density = dm.density
    private val handler = Handler(Looper.getMainLooper())

    private var unit = 6f * density
    private var bodyW = 0f
    private var bodyH = 0f
    private var margin = 0f
    private var bubbleH = 0f
    private var viewW = 0f
    private var viewH = 0f

    private var dispW = 0
    private var dispH = 0
    private var navBarH = 0

    private var added = false
    var screenActive = true

    private var bubbleText: String? = null
    private var bubbleUntil = 0L

    private var brain: BrainHandle? = null
    private var animator: AnimatorHandle? = null
    private var snapshot: BrainSnapshot? = null

    private lateinit var view: View
    private lateinit var lp: WindowManager.LayoutParams
    private lateinit var hitView: View
    private lateinit var hitLp: WindowManager.LayoutParams
    private var hitOx = 0f
    private var hitOy = 0f
    private var hitW = 0f
    private var hitH = 0f
    private var lastPushX = Int.MIN_VALUE
    private var lastPushY = Int.MIN_VALUE

    private val paintBody = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val paintBubble = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.FILL
        color = 0xF21C1D22.toInt()
    }
    private val paintBubbleStroke = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = density
        color = 0x33FFFFFF
    }
    private val paintParticle = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private val paintText = TextPaint(Paint.ANTI_ALIAS_FLAG).apply {
        textSize = 13f * 1f
        color = 0xFFEDEDED.toInt()
        textAlign = Paint.Align.LEFT
    }

    private var heartRows: List<String> = emptyList()
    private var heartScale = 4
    private var heartW = 0f

    // Цикл на Choreographer: кадры ровно по vsync; каденс покоя/сна решает
    // Rust-аниматор, движение шагает каждый vsync.
    private val choreographer: Choreographer? by lazy {
        runCatching { Choreographer.getInstance() }.getOrNull()
    }
    private var framePending = false
    private var lastFrameStepMs = 0L
    private var lastStepMs = 0L
    private var positionDirty = false
    private var frameErrors = 0
    private val idleKick = Runnable { armFrame() }
    private val frameCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            framePending = false
            if (!added) return
            try {
                val nowMs = frameTimeNanos / 1_000_000L
                val anim = animator
                if (anim != null) {
                    anim.setSleeping(snapshot?.state == BrainState.SLEEP, nowMs)
                    anim.setScreenOn(screenActive, nowMs)
                    anim.setPowerSave(powerSaveMode())
                    val snap = snapshot
                    val needsMove = positionDirty || snap != null && (
                        snap.state == BrainState.FLY || snap.state == BrainState.FLEE ||
                            snap.state == BrainState.WALK || snap.state == BrainState.DRAG ||
                            snap.state == BrainState.PET || snap.hopActive || snap.dancing ||
                            snap.dissolve != snap.dissolveTarget ||
                            snap.x.roundToInt() != lastPushX || snap.y.roundToInt() != lastPushY
                        )
                    val decision = anim.tick(nowMs)
                    if (decision.draw || needsMove) {
                        lastFrameStepMs = nowMs
                        step()
                        positionDirty = false
                    }
                    val delay = if (needsMove) 0L else (decision.nextAtMs - nowMs).coerceIn(16L, 1000L)
                    if (delay <= 16L) {
                        armFrame()
                    } else {
                        handler.removeCallbacks(idleKick)
                        handler.postDelayed(idleKick, delay)
                    }
                } else {
                    val gap = if (snapshot?.state == BrainState.SLEEP) 1000L else 50L
                    if (nowMs - lastFrameStepMs >= gap) {
                        lastFrameStepMs = nowMs
                        step()
                    }
                    handler.removeCallbacks(idleKick)
                    handler.postDelayed(idleKick, gap)
                }
                frameErrors = 0
            } catch (_: Exception) {
                frameErrors++
                if (frameErrors <= 10) handler.postDelayed(idleKick, 2000L)
            }
        }

        private fun powerSaveMode(): Boolean {
            val pm = context.getSystemService(Context.POWER_SERVICE) as? PowerManager
            return pm?.isPowerSaveMode ?: false
        }
    }

    private val petRunnable = Runnable {
        if (!added) return@Runnable
        val b = brain ?: return@Runnable
        execute(b.onPetHold(uptime(), metrics(), brainConfig()))
        refreshSnapshot(uptime())
        armFrame()
    }

    private val greetingRunnable = Runnable {
        if (added) {
            val b = brain
            if (b != null) {
                execute(b.greeting(uptime(), metrics(), brainConfig()))
                refreshSnapshot(uptime())
            }
            armFrame()
        }
    }

    init {
        initMetrics()
        buildView()
        buildParams()
    }

    private fun uptime(): Long = SystemClock.elapsedRealtime()

    private fun metrics(): Metrics =
        Metrics(unit, margin, bodyW, bodyH, bubbleH, viewW, viewH, dispW, dispH, navBarH, density)

    private fun brainConfig(): BrainConfig =
        BrainConfig(prefs.wander, prefs.gravity, prefs.dance, prefs.phrases, screenActive, prefs.sleepSeconds)

    private fun brainHandle(): BrainHandle? {
        if (brain == null) brain = RustCore.newBrain(System.nanoTime())
        return brain
    }

    private fun refreshSnapshot(now: Long) {
        val b = brain ?: return
        snapshot = b.snapshot(now, metrics())
    }

    private fun execute(cmds: List<BrainCommand>) {
        for (c in cmds) {
            when (c) {
                is BrainCommand.Say -> sayText(c.category, c.durationMs)
                BrainCommand.Purr -> PetSounds.purr(context)
                BrainCommand.SavePos -> savePos()
                BrainCommand.HideForFlee -> hideForFleeWindow()
                BrainCommand.SchedulePetHold -> {
                    handler.removeCallbacks(petRunnable)
                    handler.postDelayed(petRunnable, PET_HOLD_MS)
                }
                BrainCommand.CancelPetHold -> handler.removeCallbacks(petRunnable)
            }
        }
    }

    private fun sayText(category: String, duration: Long) {
        if (!prefs.phrases) return
        val text = RustCore.pickPhrase(prefs.lang, category, System.nanoTime()) ?: return
        bubbleText = text
        bubbleUntil = uptime() + duration
    }

    private fun onMainThread(): Boolean = Looper.myLooper() == handler.looper

    private fun armFrame() {
        if (!added || framePending) return
        if (!onMainThread()) return
        val cr = choreographer ?: return
        framePending = true
        runCatching { cr.postFrameCallback(frameCallback) }
            .onFailure { framePending = false }
    }

    private fun unarmFrame() {
        framePending = false
        handler.removeCallbacks(idleKick)
        runCatching { choreographer?.removeFrameCallback(frameCallback) }
    }

    private fun initMetrics() {
        density = context.resources.displayMetrics.density.coerceAtLeast(0.1f)
        paintBubbleStroke.strokeWidth = density
        refreshDisplaySize()
        unit = (RustCore.spriteUnitDp(prefs.size) * density).coerceAtLeast(1f)
        bodyW = unit * RustCore.spriteGridW
        bodyH = unit * RustCore.spriteGridH
        margin = max(bodyW, bodyH) * 0.25f + 10f * density
        paintText.textSize = 13f * density
        val lineH = paintText.textSize * 1.25f
        bubbleH = 3f * lineH + 14f * density
        viewW = bodyW + margin * 2f
        viewH = bodyH + margin * 2f + bubbleH
        heartRows = RustCore.spriteParticleRows("heart") ?: emptyList()
        heartScale = max(2, (paintText.textSize / 6f).toInt())
        heartW = (heartRows.firstOrNull()?.length ?: 7) * heartScale.toFloat()
        paintBody.color = RustCore.spriteBodyColor(prefs.color)
    }

    // LEFT, а не START: позиция окна оверлея считается от левого края экрана,
    // и в RTL-локали START зеркалил бы координаты, ломая привязку к пальцу.
    @SuppressLint("RtlHardcoded")
    private fun buildParams() {
        lp = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        )
        hitLp = WindowManager.LayoutParams(
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.WRAP_CONTENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCH_MODAL or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT,
        )
        lp.gravity = Gravity.TOP or Gravity.LEFT
        hitLp.gravity = Gravity.TOP or Gravity.LEFT
        lp.alpha = 0.8f
        if (Build.VERSION.SDK_INT >= 30) {
            lp.fitInsetsTypes = 0
            lp.fitInsetsSides = 0
            hitLp.fitInsetsTypes = 0
            hitLp.fitInsetsSides = 0
        }
        if (Build.VERSION.SDK_INT >= 30) {
            lp.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
            hitLp.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
        }
    }

    @SuppressLint("ClickableViewAccessibility", "ViewConstructor")
    private fun buildView() {
        view = object : View(context) {
            override fun onMeasure(widthSpec: Int, heightSpec: Int) {
                setMeasuredDimension(viewW.roundToInt(), viewH.roundToInt())
            }

            override fun onDraw(canvas: Canvas) {
                drawPetEffects(canvas)
            }
        }
        hitView = object : View(context) {
            override fun onMeasure(widthSpec: Int, heightSpec: Int) {
                setMeasuredDimension(
                    hitW.roundToInt().coerceAtLeast(1),
                    hitH.roundToInt().coerceAtLeast(1),
                )
            }

            override fun onDraw(canvas: Canvas) {
                drawPetBody(canvas)
            }

            override fun onTouchEvent(event: MotionEvent): Boolean {
                return forwardTouch(event)
            }
        }
    }

    fun show(condense: Boolean = false) {
        if (!onMainThread()) {
            handler.post { show(condense) }
            return
        }
        if (added) return
        refreshDisplaySize()
        val b = brainHandle()
        val now = uptime()
        if (b != null) {
            if (prefs.positionSaved()) {
                b.reset(now, condense, prefs.posX.toFloat(), prefs.posY.toFloat(), metrics())
            } else {
                b.reset(now, condense, null, null, metrics())
            }
            refreshSnapshot(now)
        }
        // Оба окна добавляются «всё или ничего»: если второе упадёт,
        // первое удаляем и не выставляем added — иначе остаётся ghost-окно.
        var firstOk = false
        var secondOk = false
        try {
            wm.addView(view, lp)
            firstOk = true
            wm.addView(hitView, hitLp)
            secondOk = true
            added = true
        } catch (_: Exception) {
            added = false
        }
        if (!added) {
            if (firstOk) runCatching { wm.removeView(view) }
            if (secondOk) runCatching { wm.removeView(hitView) }
            return
        }
        pushWindow()
        lastFrameStepMs = 0L
        lastStepMs = now
        animator = RustCore.newAnimator(now)
        armFrame()
        handler.removeCallbacks(greetingRunnable)
        handler.postDelayed(greetingRunnable, 700L)
    }

    fun hide() {
        if (!onMainThread()) {
            handler.post { hide() }
            return
        }
        unarmFrame()
        handler.removeCallbacks(returnRunnable)
        handler.removeCallbacks(greetingRunnable)
        handler.removeCallbacks(petRunnable)
        if (added) {
            savePos()
            try {
                wm.removeView(hitView)
            } catch (_: Exception) {
            }
            try {
                wm.removeView(view)
            } catch (_: Exception) {
            }
            added = false
        }
        brain?.hide()
        refreshSnapshot(uptime())
    }

    private val returnRunnable = Runnable {
        if (!added && screenActive) {
            show(condense = true)
            sayText("back", BUBBLE_MS)
        }
    }

    fun resetPosition() {
        if (!onMainThread()) {
            handler.post { resetPosition() }
            return
        }
        prefs.posX = Int.MIN_VALUE
        prefs.posY = Int.MIN_VALUE
        initMetrics()
        val b = brainHandle() ?: return
        execute(b.resetPosition(uptime(), metrics()))
        refreshSnapshot(uptime())
        savePos()
        pushWindow()
        view.requestLayout()
        hitView.requestLayout()
        view.invalidate()
        hitView.invalidate()
    }

    fun applyConfig() {
        if (!onMainThread()) {
            handler.post { applyConfig() }
            return
        }
        initMetrics()
        brain?.applyConfig(metrics())
        refreshSnapshot(uptime())
        view.requestLayout()
        hitView.requestLayout()
        view.invalidate()
        if (added) {
            try {
                wm.updateViewLayout(view, lp)
            } catch (_: Exception) {
            }
            try {
                wm.updateViewLayout(hitView, hitLp)
            } catch (_: Exception) {
            }
        }
        pushWindow()
    }

    private fun step() {
        val b = brain ?: return
        val now = uptime()
        val dt = ((now - lastStepMs).coerceAtLeast(0L)) / 1000f
        lastStepMs = now
        try {
            execute(b.step(now, dt, metrics(), brainConfig()))
            refreshSnapshot(now)
            pushWindow()
        } catch (_: Exception) {
        }
        view.invalidate()
        hitView.invalidate()
    }

    /** Речь с готовым текстом от сервиса (фраза уже выбрана Rust-ядром). */
    fun speakText(text: String, duration: Long = BUBBLE_MS) {
        if (!prefs.phrases) return
        bubbleText = text
        bubbleUntil = uptime() + duration
    }

    /**
     * Реакция на событие телефона: клип и кулдаун выбирает Rust (reactions),
     * показ — мозг (overlay_brain.react_clip).
     */
    fun reactTo(event: ReactionEvent) {
        if (snapshot?.state == BrainState.FLEE) return
        val clip = RustCore.react(event, snapshot?.state == BrainState.SLEEP, prefs.tgAlive, uptime()) ?: return
        animator?.play(clip, uptime())
        val b = brain ?: return
        execute(b.reactClip(clip, event, uptime(), metrics(), brainConfig()))
        refreshSnapshot(uptime())
        armFrame()
    }

    fun setDance(active: Boolean) {
        val b = brain ?: return
        execute(b.setDance(active, uptime(), metrics(), brainConfig()))
        refreshSnapshot(uptime())
        armFrame()
    }

    private fun bodyTop(): Float = margin + bubbleH

    @SuppressLint("InternalInsetResource", "DiscouragedApi")
    private fun refreshDisplaySize() {
        if (Build.VERSION.SDK_INT >= 30) {
            val metrics = wm.currentWindowMetrics
            dispW = metrics.bounds.width()
            dispH = metrics.bounds.height()
            navBarH = metrics.windowInsets.getInsets(WindowInsets.Type.navigationBars()).bottom
        } else {
            @Suppress("DEPRECATION")
            val m = android.util.DisplayMetrics()
            @Suppress("DEPRECATION")
            wm.defaultDisplay.getMetrics(m)
            dispW = m.widthPixels
            dispH = m.heightPixels
            // До API 30 WindowMetrics не отдаёт инсеты — берём системный размер навбара.
            val res = context.resources
            val id = res.getIdentifier("navigation_bar_height", "dimen", "android")
            navBarH = if (id > 0) res.getDimensionPixelSize(id) else (48f * density).toInt()
        }
    }

    /** Поворот / смена конфигурации: пересчитать метрики и переприжать окно. */
    fun onDisplayChanged() {
        if (!onMainThread()) {
            handler.post { onDisplayChanged() }
            return
        }
        initMetrics()
        brain?.clampBounds(metrics())
        refreshSnapshot(uptime())
        pushWindow()
        view.requestLayout()
        hitView.requestLayout()
        view.invalidate()
        hitView.invalidate()
    }

    private fun savePos() {
        val snap = snapshot ?: return
        prefs.posX = snap.x.roundToInt()
        prefs.posY = snap.y.roundToInt()
    }

    private fun pushWindow() {
        val snap = snapshot ?: return
        val nx = snap.x.roundToInt()
        val ny = snap.y.roundToInt()
        if (lp.x != nx || lp.y != ny) {
            lp.x = nx
            lp.y = ny
            lastPushX = nx
            lastPushY = ny
            if (added) {
                try {
                    wm.updateViewLayout(view, lp)
                } catch (_: Exception) {
                }
            }
        }
        pushHitWindow()
    }

    private fun pushHitWindow() {
        val snap = snapshot ?: return
        hitW = snap.hitW
        hitH = snap.hitH
        hitOx = snap.hitOx
        hitOy = snap.hitOy
        val gx = snap.x + margin
        val gy = snap.y + bodyTop() + snap.rise
        val hx = (gx + hitOx).roundToInt()
        val hy = (gy + hitOy).roundToInt()
        val newW = hitW.roundToInt().coerceAtLeast(1)
        val newH = hitH.roundToInt().coerceAtLeast(1)
        val sizeChanged = newW != hitLp.width || newH != hitLp.height
        if (sizeChanged) {
            hitLp.width = newW
            hitLp.height = newH
            hitView.requestLayout()
        }
        if (hitLp.x == hx && hitLp.y == hy && !sizeChanged) return
        hitLp.x = hx
        hitLp.y = hy
        if (added) {
            try {
                wm.updateViewLayout(hitView, hitLp)
            } catch (_: Exception) {
            }
        }
    }

    private fun hideForFleeWindow() {
        if (!added) return
        handler.removeCallbacks(petRunnable)
        handler.removeCallbacks(greetingRunnable)
        savePos()
        unarmFrame()
        try {
            wm.removeView(hitView)
        } catch (_: Exception) {
        }
        try {
            wm.removeView(view)
        } catch (_: Exception) {
        }
        added = false
        handler.removeCallbacks(returnRunnable)
        handler.postDelayed(returnRunnable, FLEE_HIDE_MS)
    }

    private fun forwardTouch(event: MotionEvent): Boolean {
        val b = brain ?: return true
        val now = uptime()
        val m = metrics()
        val cfg = brainConfig()
        val cmds = when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> b.onDown(now, event.rawX, event.rawY, m, cfg)
            MotionEvent.ACTION_MOVE -> b.onMove(now, event.rawX, event.rawY, m, cfg)
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL ->
                b.onUp(now, event.actionMasked == MotionEvent.ACTION_CANCEL, m, cfg)
            else -> emptyList()
        }
        execute(cmds)
        refreshSnapshot(now)
        positionDirty = true
        armFrame()
        return true
    }

    private fun drawPetBody(canvas: Canvas) {
        val snap = snapshot ?: return
        val ox = -hitOx
        val oy = -hitOy
        val rot = snap.tilt
        if (rot != 0f) {
            canvas.save()
            canvas.rotate(rot, hitW / 2f, hitH / 2f)
        }
        if (snap.dissolve >= 1f && snap.state != BrainState.FLEE) {
            drawSleepPile(canvas, ox, oy)
        } else {
            drawSprite(canvas, ox, oy, snap.pose.copy(paletteIndex = prefs.color))
        }
        if (rot != 0f) canvas.restore()
    }

    private fun drawPetEffects(canvas: Canvas) {
        val snap = snapshot
        if (snap != null) {
            for (p in snap.particles) {
                paintParticle.alpha = (p.alphaFraction * 255f).roundToInt().coerceIn(0, 255)
                drawParticleView(canvas, p)
            }
        }
        paintParticle.alpha = 255
        drawBubble(canvas, uptime())
    }

    private fun drawSleepPile(canvas: Canvas, ox: Float, oy: Float) {
        val u = unit
        val baseY = oy + bodyH * 0.78f
        for (c in RustCore.sleepPileCells(prefs.color)) {
            paintBody.color = c.color.toInt()
            canvas.drawRect(ox + c.x0 * u, baseY + c.y0 * u, ox + c.x1 * u, baseY + c.y1 * u, paintBody)
        }
    }

    private fun drawParticleView(canvas: Canvas, p: ParticleView) {
        if (p.kind == "block") {
            paintParticle.color = RustCore.spriteBodyColor(prefs.color)
            canvas.drawRect(p.x, p.y, p.x + p.w, p.y + p.h, paintParticle)
            return
        }
        val scale = RustCore.spriteParticleScale(p.kind, unit).toFloat()
        for (c in RustCore.patternCells(p.kind)) {
            paintParticle.color = c.color.toInt()
            canvas.drawRect(
                p.x + c.x0 * scale,
                p.y + c.y0 * scale,
                p.x + c.x1 * scale,
                p.y + c.y1 * scale,
                paintParticle,
            )
        }
    }

    private fun drawSprite(canvas: Canvas, ox: Float, oy: Float, params: BodyParams) {
        val u = unit
        for (c in RustCore.bodyCells(params)) {
            paintBody.color = c.color.toInt()
            canvas.drawRect(ox + c.x0 * u, oy + c.y0 * u, ox + c.x1 * u, oy + c.y1 * u, paintBody)
        }
    }

    private fun drawBubble(canvas: Canvas, now: Long) {
        val text = bubbleText ?: return
        if (bubbleUntil <= now) return
        val pad = 8f * density
        val lineH0 = paintText.textSize * 1.25f
        val maxW = (viewW - pad * 2f - 8f * density)
            .coerceAtLeast(lineH0 * 2f)
        val lineH = paintText.textSize * 1.25f
        val lines = wrapText(text, maxW, 3)
        val widths = lines.map { measureWithHearts(it) }
        val w = min(maxW, (widths.maxOrNull() ?: 0f) + pad * 2f)
        val h = lines.size * lineH + pad * 1.6f
        val left = (viewW - w) / 2f
        val petTop = bodyTop() + (snapshot?.rise ?: 0f)
        var bottomEdge = min(margin + bubbleH - 2f * density, petTop - 2f * density)
        if (bottomEdge - h < 0f) bottomEdge = h
        val top = bottomEdge - h
        val rect = RectF(left, top, left + w, bottomEdge)
        val corner = (unit * 2.2f).coerceAtMost(w / 2f).coerceAtMost((bottomEdge - top) / 2f)
        canvas.drawRoundRect(rect, corner, corner, paintBubble)
        canvas.drawRoundRect(rect, unit * 2.2f, unit * 2.2f, paintBubbleStroke)

        val tail = android.graphics.Path()
        val tailX = margin + bodyW / 2f
        tail.moveTo(tailX - unit * 1.2f, rect.bottom - 1f)
        tail.lineTo(tailX + unit * 1.2f, rect.bottom - 1f)
        tail.lineTo(tailX, rect.bottom + unit * 1.4f)
        tail.close()
        canvas.drawPath(tail, paintBubble)
        canvas.drawPath(tail, paintBubbleStroke)

        var ly = top + pad * 0.8f + lineH * 0.85f
        for (line in lines) {
            val lineW = measureWithHearts(line)
            var lx = left + (w - lineW) / 2f
            lx = drawTextWithHearts(canvas, line, lx, ly)
            ly += lineH
        }
    }

    private fun measureWithHearts(text: String): Float {
        var w = 0f
        var run = StringBuilder()
        for (ch in text) {
            if (ch == '\u2665') {
                w += paintText.measureText(run.toString())
                run = StringBuilder()
                w += heartW
            } else {
                run.append(ch)
            }
        }
        w += paintText.measureText(run.toString())
        return w
    }

    private fun drawTextWithHearts(canvas: Canvas, text: String, x: Float, baseline: Float): Float {
        var cursor = x
        var run = StringBuilder()
        fun flush() {
            if (run.isEmpty()) return
            val s = run.toString()
            canvas.drawText(s, cursor, baseline, paintText)
            cursor += paintText.measureText(s)
            run = StringBuilder()
        }
        for (ch in text) {
            if (ch == '\u2665') {
                flush()
                drawHeartGlyph(canvas, cursor, baseline)
                cursor += heartW
            } else {
                run.append(ch)
            }
        }
        flush()
        return cursor
    }

    private fun drawHeartGlyph(canvas: Canvas, x: Float, baseline: Float) {
        val s = heartScale.toFloat()
        val h = heartRows.size
        val top = baseline - paintText.textSize * 0.9f
        for (r in 0 until h) {
            val row = heartRows[r]
            for (c in row.indices) {
                if (row[c] != 'X') continue
                paintParticle.color = RustCore.spriteParticleColor("heart", 'X') ?: 0xFFFF5C7A.toInt()
                paintParticle.alpha = 255
                canvas.drawRect(
                    x + c * s,
                    top + r * s,
                    x + (c + 1) * s,
                    top + (r + 1) * s,
                    paintParticle,
                )
            }
        }
    }

    private fun wrapText(text: String, maxW: Float, maxLines: Int): List<String> {
        val safeMaxW = maxW.coerceAtLeast(paintText.textSize)
        val words = text.split(" ")
        val lines = ArrayList<String>()
        var current = StringBuilder()
        for (word in words) {
            val candidate = if (current.isEmpty()) word else current.toString() + " " + word
            if (current.isEmpty() || measureWithHearts(candidate) <= maxW) {
                current.clear()
                current.append(candidate)
            } else {
                lines.add(current.toString())
                current = StringBuilder(word)
                if (lines.size == maxLines) break
            }
        }
        if (current.isNotEmpty() && lines.size < maxLines) lines.add(current.toString())
        if (lines.size > maxLines) lines.subList(maxLines, lines.size).clear()
        if (lines.isNotEmpty()) {
            val lastIdx = lines.size - 1
            lines[lastIdx] = TextUtils.ellipsize(lines[lastIdx], paintText, safeMaxW, TextUtils.TruncateAt.END).toString()
        }
        return lines
    }
}