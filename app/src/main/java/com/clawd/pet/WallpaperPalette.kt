package com.clawd.pet

import android.annotation.SuppressLint
import android.app.WallpaperManager
import android.content.Context
import android.graphics.Bitmap
import android.graphics.drawable.BitmapDrawable
import android.os.Build

/**
 * Разовый подбор окраса питомца под доминирующий цвет обоев.
 * Математика (бакеты, средний цвет, ближайшая палитра) — в Rust-ядре (wallpaper);
 * здесь только Android-доступ к обоям и даунскейл до 24x24.
 * Вызывается только по нажатию кнопки — ни таймеров, ни фоновой работы.
 */
object WallpaperPalette {

    /** Индекс ближайшей палитры Sprite к доминирующему цвету обоев, или null. */
    fun matchColorIndex(context: Context): Int? {
        return try {
            val wm = WallpaperManager.getInstance(context)
            val dominant = systemPrimaryColor(wm) ?: bitmapDominantColor(wm) ?: return null
            val r = (dominant shr 16) and 0xFF
            val g = (dominant shr 8) and 0xFF
            val b = dominant and 0xFF
            RustCore.nearestPalette(r, g, b).takeIf { it >= 0 }
        } catch (_: Exception) {
            null
        }
    }

    /** API 31+: системный цвет обоев напрямую — работает и с живыми обоями. */
    private fun systemPrimaryColor(wm: WallpaperManager): Int? {
        if (Build.VERSION.SDK_INT < 31) return null
        return try {
            wm.getWallpaperColors(WallpaperManager.FLAG_SYSTEM)?.primaryColor?.toArgb()
        } catch (_: Exception) {
            null
        }
    }

    /**
     * Фолбэк: анализ битмапа обоев (API < 31 или цвета недоступны).
     * getDrawable требует READ_EXTERNAL_STORAGE на старых API, но у нас
     * minSdk 26 и разрешение не запрашивается — при отказе ловим SecurityException
     * и возвращаем null, поэтому доступ объявлен безопасным.
     */
    @SuppressLint("MissingPermission")
    private fun bitmapDominantColor(wm: WallpaperManager): Int? {
        val bmp = try {
            (wm.drawable as? BitmapDrawable)?.bitmap
        } catch (_: Exception) {
            null
        } ?: return null
        return dominantColor(bmp)
    }

    /** Доминирующий цвет: даунскейл до 24x24, байты уходят в Rust. */
    private fun dominantColor(src: Bitmap): Int? {
        // Даунскейл обязателен: анализ обоев в полном размере убьёт память.
        // Скейл — новый битмап, поэтому recycling — нашей ответственности.
        val scaled = src.width != 24 || src.height != 24
        val small = if (scaled) Bitmap.createScaledBitmap(src, 24, 24, true) else src
        try {
            val pixels = IntArray(24 * 24)
            small.getPixels(pixels, 0, 24, 0, 0, 24, 24)
            val bytes = ByteArray(pixels.size * 4)
            for (i in pixels.indices) {
                val c = pixels[i]
                bytes[i * 4] = ((c shr 16) and 0xFF).toByte()
                bytes[i * 4 + 1] = ((c shr 8) and 0xFF).toByte()
                bytes[i * 4 + 2] = (c and 0xFF).toByte()
                bytes[i * 4 + 3] = ((c ushr 24) and 0xFF).toByte()
            }
            val rgb = RustCore.dominantColor(bytes, 24, 24, 4) ?: return null
            return (0xFF shl 24) or (rgb.r.toInt() shl 16) or (rgb.g.toInt() shl 8) or rgb.b.toInt()
        } finally {
            if (scaled) small.recycle()
        }
    }
}