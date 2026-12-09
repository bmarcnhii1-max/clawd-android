package com.clawd.pet

/**
 * Строки интерфейса: единственная копия данных живёт в Rust-ядре
 * (ui_strings в clawd-core), здесь только тонкий доступ через RustCore.
 * Если ядро недоступно, str() отдаёт ключ, а t() - пустую карту:
 * .so всегда едет в APK, поэтому этот путь - только страховка.
 */
object I18n {
    private val cache = HashMap<String, Map<String, Any>>()

    @Synchronized
    fun t(lang: String): Map<String, Any> {
        val key = if (lang == "en") "en" else "ru"
        cache[key]?.let { return it }
        val entries = RustCore.uiEntries(key)
        val map = HashMap<String, Any>()
        if (entries != null) {
            for (e in entries) {
                if (e.items.isNotEmpty()) {
                    map[e.key] = e.items
                } else {
                    map[e.key] = e.value
                }
            }
        }
        cache[key] = map
        return map
    }

    fun str(lang: String, key: String): String =
        (t(lang)[key] as? String) ?: (t("ru")[key] as? String) ?: key

    @Suppress("UNCHECKED_CAST")
    fun list(lang: String, key: String): List<String> =
        (t(lang)[key] as? List<String>) ?: (t("ru")[key] as? List<String>) ?: emptyList()
}