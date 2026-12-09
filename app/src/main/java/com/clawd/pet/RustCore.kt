package com.clawd.pet

import com.clawd.pet.rust.TgDecay
import com.clawd.pet.rust.TgSnapshot
import com.clawd.pet.rust.`applyDecay`
import com.clawd.pet.rust.NoiseBurst
import com.clawd.pet.rust.PurrSpec
import com.clawd.pet.rust.RgbColor
import com.clawd.pet.rust.SweepTone
import com.clawd.pet.rust.TgAction
import com.clawd.pet.rust.applyTgAction
import com.clawd.pet.rust.carePhrase
import com.clawd.pet.rust.chirpSweeps
import com.clawd.pet.rust.`coreVersion`
import com.clawd.pet.rust.dominantColorFromBytes
import com.clawd.pet.rust.munchNoises
import com.clawd.pet.rust.nearestPaletteIndex
import com.clawd.pet.rust.pickPhrase
import com.clawd.pet.rust.purrSpec
import com.clawd.pet.rust.remindPhrase

/**
 * Тонкая обёртка над Rust-ядром (UniFFI + JNA).
 * Любая ошибка загрузки .so не роняет приложение: вызывающий откатывается на Kotlin.
 */
object RustCore {
    /** Версия ядра или null, если библиотека недоступна на этом ABI. */
    val version: String? by lazy {
        runCatching { `coreVersion`() }
            .onSuccess { android.util.Log.i("RustCore", "uniffi core $it loaded") }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    val available: Boolean get() = version != null

    fun decay(state: TgSnapshot, nowMs: Long): TgDecay? {
        if (!available) return null
        return runCatching { `applyDecay`(state, nowMs) }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    fun applyTgAction(snapshot: TgSnapshot, action: TgAction, nowMs: Long): TgSnapshot? {
        if (!available) return null
        return runCatching { applyTgAction(snapshot, action, nowMs) }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    fun pickPhrase(lang: String, category: String, seed: Long): String? {
        if (!available) return null
        return runCatching { pickPhrase(lang, category, seed) }.getOrNull()
    }

    fun carePhrase(lang: String, worst: Int, alive: Boolean, seed: Long): String? {
        if (!available) return null
        return runCatching { carePhrase(lang, worst, alive, seed) }.getOrNull()
    }

    fun remindPhrase(lang: String, seed: Long): String? {
        if (!available) return null
        return runCatching { remindPhrase(lang, seed) }.getOrNull()
    }

    fun dominantColor(pixels: ByteArray, width: Int, height: Int, channels: Int): RgbColor? {
        if (!available) return null
        return runCatching {
            dominantColorFromBytes(pixels, width.toUInt(), height.toUInt(), channels.toUInt())
        }.getOrNull()
    }

    fun nearestPalette(r: Int, g: Int, b: Int): Int {
        if (!available) return -1
        return runCatching {
            nearestPaletteIndex(
                r.coerceIn(0, 255).toUByte(),
                g.coerceIn(0, 255).toUByte(),
                b.coerceIn(0, 255).toUByte(),
            )
        }.getOrDefault(-1)
    }

    fun chirpSweeps(): List<SweepTone> =
        if (!available) emptyList() else runCatching { chirpSweeps() }.getOrDefault(emptyList())

    fun purrSpec(): PurrSpec? {
        if (!available) return null
        return runCatching { purrSpec() }.getOrNull()
    }

    fun munchNoises(): List<NoiseBurst> =
        if (!available) emptyList() else runCatching { munchNoises() }.getOrDefault(emptyList())
}
