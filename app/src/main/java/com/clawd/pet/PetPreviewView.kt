package com.clawd.pet

import android.content.Context
import android.graphics.Canvas
import android.graphics.Paint
import android.os.SystemClock
import android.view.View
import com.clawd.pet.rust.PreviewHandle
import com.clawd.pet.rust.PreviewMode
import kotlin.math.max
import kotlin.math.roundToInt

/**
 * Мини-питомец для экранов и мини-игр.
 * Анимация (фаза, моргание, походка, частицы-пылинки, zzz) считается в Rust-ядре
 * (preview); здесь только Android View, измерение и вывод rect-ов на Canvas.
 */
class PetPreviewView @JvmOverloads constructor(
    context: Context,
    attrs: android.util.AttributeSet? = null,
) : View(context, attrs) {

    private val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.FILL }
    private var colorIndex = 0
    private var sizeIndex = 1
    private var running = true
    private var visible = true
    private var mode = MODE_ALIVE
    private var lastFrameMs = 0L
    private var handle: PreviewHandle? = null

    companion object {
        const val MODE_ALIVE = 0
        const val MODE_SLEEP = 1
        const val MODE_DEAD = 2
        const val MODE_SAD = 3
        const val BURST_PLAY = 0
        const val BURST_FEED = 1
    }

    private fun preview(): PreviewHandle? {
        if (handle == null) handle = RustCore.newPreview()
        return handle
    }

    private fun rustMode(): PreviewMode = when (mode) {
        MODE_SLEEP -> PreviewMode.SLEEP
        MODE_DEAD -> PreviewMode.DEAD
        MODE_SAD -> PreviewMode.SAD
        else -> PreviewMode.ALIVE
    }

    fun setPet(color: Int, size: Int) {
        colorIndex = color
        sizeIndex = size
        requestLayout()
        invalidate()
    }

    fun setRunning(value: Boolean) {
        running = value
        invalidate()
    }

    fun setMode(value: Int) {
        mode = value
        preview()?.setMode(rustMode())
        invalidate()
    }

    fun setVigor(value: Float) {
        preview()?.setVigor(value)
        invalidate()
    }

    fun burst(kind: Int) {
        val h = preview() ?: return
        val d = resources.displayMetrics.density
        val u = RustCore.spriteUnitDp(sizeIndex) * d
        // До layout width/height равны 0 — Rust подставит размер сетки.
        val wu = if (width > 0 && u > 0f) width / u else 0f
        val hu = if (height > 0 && u > 0f) height / u else 0f
        h.burst(kind.toUInt(), wu, hu, System.nanoTime())
        invalidate()
    }

    override fun onWindowVisibilityChanged(visibility: Int) {
        super.onWindowVisibilityChanged(visibility)
        visible = visibility == View.VISIBLE
        invalidate()
    }

    override fun onDetachedFromWindow() {
        visible = false
        super.onDetachedFromWindow()
    }

    override fun onMeasure(widthSpec: Int, heightSpec: Int) {
        val d = resources.displayMetrics.density
        val u = RustCore.spriteUnitDp(sizeIndex) * d
        val bodyW = u * RustCore.spriteGridW
        val bodyH = u * RustCore.spriteGridH
        val pad = max(bodyW, bodyH) * 0.12f
        setMeasuredDimension(
            resolveSize((bodyW + pad * 2f).roundToInt(), widthSpec),
            resolveSize((bodyH + pad * 2f).roundToInt(), heightSpec),
        )
    }

    override fun onDraw(canvas: Canvas) {
        super.onDraw(canvas)
        val h = preview() ?: return
        // Первый кадр после создания: dt считаем обычным шагом, не огромным.
        val now = SystemClock.uptimeMillis()
        val dt = if (lastFrameMs == 0L) 16L else (now - lastFrameMs).coerceIn(0L, 250L)
        lastFrameMs = now
        val frame = h.frame(running, visible, colorIndex, dt)
        val d = resources.displayMetrics.density
        val u = RustCore.spriteUnitDp(sizeIndex) * d
        val bodyW = u * RustCore.spriteGridW
        val bodyH = u * RustCore.spriteGridH
        val ox = (width - bodyW) / 2f
        val oy = (height - bodyH) / 2f
        val bouncePx = frame.bounceUnits * u
        for (c in frame.cells) {
            paint.color = c.color.toInt()
            paint.alpha = 255
            canvas.drawRect(
                ox + c.x0 * u,
                oy + c.y0 * u + bouncePx,
                ox + c.x1 * u,
                oy + c.y1 * u + bouncePx,
                paint,
            )
        }
        val zzz = frame.zzz
        if (zzz != null) {
            paint.color = RustCore.spriteEyeColor(colorIndex)
            paint.textSize = u * 3.2f
            paint.isFakeBoldText = true
            canvas.drawText("Z", ox + zzz.x1 * u, oy + zzz.y1 * u, paint)
            canvas.drawText("z", ox + zzz.x2 * u, oy + zzz.y2 * u, paint)
            paint.isFakeBoldText = false
        }
        for (p in frame.puffs) {
            paint.color = p.color.toInt()
            paint.alpha = (255f * p.alphaFraction).toInt().coerceIn(0, 255)
            val half = p.half * u
            canvas.drawRect(p.cx * u - half, p.cy * u - half, p.cx * u + half, p.cy * u + half, paint)
        }
        paint.alpha = 255
        if (visible) {
            val delay = when {
                frame.puffs.isNotEmpty() -> 16L
                frame.stepDelayMs > 0 && running -> frame.stepDelayMs
                else -> 0L
            }
            if (delay > 0L) postInvalidateDelayed(delay)
        }
    }
}