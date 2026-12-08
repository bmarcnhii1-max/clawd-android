package com.clawd.pet

import com.clawd.pet.rust.TgDecay
import com.clawd.pet.rust.TgSnapshot
import com.clawd.pet.rust.`applyDecay`
import com.clawd.pet.rust.`coreVersion`

/**
 * Тонкая обёртка над Rust-ядром (UniFFI + JNA).
 * Любая ошибка загрузки .so не роняет приложение: вызывающий откатывается на Kotlin.
 */
object RustCore {
    /** Версия ядра или null, если библиотека недоступна на этом ABI. */
    val version: String? by lazy {
        runCatching { `coreVersion`() }
            .onFailure { it.printStackTrace() }
            .getOrNull()
    }

    val available: Boolean get() = version != null

    fun decay(state: TgSnapshot, nowMs: Long): TgDecay? =
        runCatching { `applyDecay`(state, nowMs) }
            .onFailure { it.printStackTrace() }
            .getOrNull()
}
