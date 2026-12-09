package com.clawd.pet

import com.clawd.pet.rust.TgSnapshot

/**
 * Тамагочи: вся логика decay и статов живёт в Rust-ядре (tg / tg_actions).
 * Здесь только потолок шкалы для UI-клемпов и тонкие вызовы в ядро.
 * Старого Kotlin-fallback decay больше нет: Rust - единственный источник правды.
 */
object Tg {
    const val MAX = 10

    fun applyDecay(prefs: Prefs) {
        val snapshot = TgSnapshot(
            hunger = prefs.tgHunger,
            mood = prefs.tgMood,
            energy = prefs.tgEnergy,
            health = prefs.tgHealth,
            sleeping = prefs.tgSleeping,
            alive = prefs.tgAlive,
            updatedAt = prefs.tgUpdatedAt,
            lastCare = prefs.tgLastCare,
        )
        val result = RustCore.decay(snapshot, System.currentTimeMillis()) ?: return
        if (result.changed) {
            val s = result.state
            prefs.batchTg(
                s.hunger, s.mood, s.energy, s.health,
                s.sleeping, s.alive, s.updatedAt, s.lastCare,
            )
        }
    }

    fun worst(prefs: Prefs): Int =
        RustCore.tgWorst(prefs.tgHunger, prefs.tgMood, prefs.tgEnergy, prefs.tgHealth)
}