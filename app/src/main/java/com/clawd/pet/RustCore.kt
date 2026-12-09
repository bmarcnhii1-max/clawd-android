package com.clawd.pet

import com.clawd.pet.rust.TgDecay
import com.clawd.pet.rust.TgSnapshot
import com.clawd.pet.rust.`applyDecay`
import com.clawd.pet.rust.AnimatorHandle
import com.clawd.pet.rust.BodyCell
import com.clawd.pet.rust.BodyParams
import com.clawd.pet.rust.PreviewHandle
import com.clawd.pet.rust.Clip
import com.clawd.pet.rust.NoiseBurst
import com.clawd.pet.rust.ReactionEvent
import com.clawd.pet.rust.ReactionHandle
import com.clawd.pet.rust.PurrSpec
import com.clawd.pet.rust.RgbColor
import com.clawd.pet.rust.SweepTone
import com.clawd.pet.rust.TgAction
import com.clawd.pet.rust.applyTgAction as rustApplyTgAction
import com.clawd.pet.rust.carePhrase as rustCarePhrase
import com.clawd.pet.rust.chirpSweeps as rustChirpSweeps
import com.clawd.pet.rust.`coreVersion`
import com.clawd.pet.rust.bodyCells as rustBodyCells
import com.clawd.pet.rust.cellHash as rustCellHash
import com.clawd.pet.rust.sleepPileCells as rustSleepPileCells
import com.clawd.pet.rust.dominantColorFromBytes
import com.clawd.pet.rust.munchNoises as rustMunchNoises
import com.clawd.pet.rust.nearestPaletteIndex
import com.clawd.pet.rust.pickPhrase as rustPickPhrase
import com.clawd.pet.rust.purrSpec as rustPurrSpec
import com.clawd.pet.rust.remindPhrase as rustRemindPhrase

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

    private val reactionHandle: ReactionHandle? by lazy {
        runCatching { ReactionHandle() }.getOrNull()
    }

    /** Реакция питомца на событие: клип выбирает Rust (reactions) с кулдауном. */
    fun react(event: ReactionEvent, sleeping: Boolean, alive: Boolean, nowMs: Long): Clip? {
        val h = reactionHandle ?: return null
        return runCatching {
            h.setSleeping(sleeping)
            h.setAlive(alive)
            h.react(event, nowMs)
        }.getOrNull()
    }

    fun newAnimator(nowMs: Long): AnimatorHandle? {
        if (!available) return null
        return runCatching { AnimatorHandle(nowMs) }.getOrNull()
    }

    fun newPreview(): PreviewHandle? {
        if (!available) return null
        return runCatching { PreviewHandle() }.getOrNull()
    }

    fun bodyCells(params: BodyParams): List<BodyCell> {
        if (!available) return emptyList()
        return runCatching { rustBodyCells(params) }.getOrDefault(emptyList())
    }

    fun sleepPileCells(paletteIndex: Int): List<BodyCell> {
        if (!available) return emptyList()
        return runCatching { rustSleepPileCells(paletteIndex) }.getOrDefault(emptyList())
    }

    /** -1, если ядро недоступно: вызывающий посчитает хэш сам. */
    fun cellHash(cx: Int, cy: Int): Float {
        if (!available) return -1f
        return runCatching { rustCellHash(cx, cy) }.getOrDefault(-1f)
    }

    fun decay(state: TgSnapshot, nowMs: Long): TgDecay? {
        if (!available) return null
        return runCatching { `applyDecay`(state, nowMs) }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    fun applyTgAction(snapshot: TgSnapshot, action: TgAction, nowMs: Long): TgSnapshot? {
        if (!available) return null
        return runCatching { rustApplyTgAction(snapshot, action, nowMs) }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    fun pickPhrase(lang: String, category: String, seed: Long): String? {
        if (!available) return null
        return runCatching { rustPickPhrase(lang, category, seed) }.getOrNull()
    }

    fun carePhrase(lang: String, worst: Int, alive: Boolean, seed: Long): String? {
        if (!available) return null
        return runCatching { rustCarePhrase(lang, worst, alive, seed) }.getOrNull()
    }

    fun remindPhrase(lang: String, seed: Long): String? {
        if (!available) return null
        return runCatching { rustRemindPhrase(lang, seed) }.getOrNull()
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
        if (!available) emptyList() else runCatching { rustChirpSweeps() }.getOrDefault(emptyList())

    fun purrSpec(): PurrSpec? {
        if (!available) return null
        return runCatching { rustPurrSpec() }.getOrNull()
    }

    fun munchNoises(): List<NoiseBurst> =
        if (!available) emptyList() else runCatching { rustMunchNoises() }.getOrDefault(emptyList())
}
