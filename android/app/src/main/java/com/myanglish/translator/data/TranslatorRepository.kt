package com.myanglish.translator.data

import android.content.Context
import android.content.SharedPreferences
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import org.json.JSONArray
import org.json.JSONObject
import uniffi.myanglish_core.SourceLanguage
import uniffi.myanglish_core.TargetLanguage
import uniffi.myanglish_core.TranslationResult
import uniffi.myanglish_core.TranslatorEngine

data class SavedTranslation(
    val id: String,
    val sourceText: String,
    val translatedText: String,
    val sourceLang: String,
    val targetLang: String,
    val timestampMs: Long,
)

class TranslatorRepository(context: Context) {

    private val prefs: SharedPreferences =
        context.applicationContext.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)

    @Volatile
    private var engine: TranslatorEngine? = null

    suspend fun ensureInitialized(): TranslatorEngine = withContext(Dispatchers.IO) {
        engine ?: synchronized(this@TranslatorRepository) {
            engine ?: TranslatorEngine().also { engine = it }
        }
    }

    suspend fun translate(
        text: String,
        source: SourceLanguage,
        target: TargetLanguage?,
    ): TranslationResult = withContext(Dispatchers.Default) {
        ensureInitialized().translate(text, source, target)
    }

    fun getHistory(): List<SavedTranslation> = readList(KEY_HISTORY)

    fun recordHistory(
        sourceText: String,
        translatedText: String,
        sourceLang: SourceLanguage,
        targetLang: TargetLanguage,
    ): List<SavedTranslation> {
        val srcTrim = sourceText.trim()
        val outTrim = translatedText.trim()
        if (srcTrim.isEmpty() || outTrim.isEmpty()) return getHistory()

        val id = "${srcTrim}__${targetLang.name}"
        val current = getHistory().toMutableList()
        current.removeAll { it.id == id }
        current.add(
            0,
            SavedTranslation(
                id = id,
                sourceText = srcTrim,
                translatedText = outTrim,
                sourceLang = sourceLang.name,
                targetLang = targetLang.name,
                timestampMs = System.currentTimeMillis(),
            )
        )
        val trimmed = current.take(MAX_HISTORY)
        writeList(KEY_HISTORY, trimmed)
        return trimmed
    }

    fun clearHistory(): List<SavedTranslation> {
        writeList(KEY_HISTORY, emptyList())
        return emptyList()
    }

    fun getStarred(): List<SavedTranslation> = readList(KEY_STARRED)

    fun toggleStarred(
        sourceText: String,
        translatedText: String,
        sourceLang: SourceLanguage,
        targetLang: TargetLanguage,
    ): List<SavedTranslation> {
        val srcTrim = sourceText.trim()
        val outTrim = translatedText.trim()
        if (srcTrim.isEmpty() || outTrim.isEmpty()) return getStarred()

        val id = "${srcTrim}__${targetLang.name}"
        val current = getStarred().toMutableList()
        val existingIdx = current.indexOfFirst { it.id == id }
        if (existingIdx >= 0) {
            current.removeAt(existingIdx)
        } else {
            current.add(
                0,
                SavedTranslation(
                    id = id,
                    sourceText = srcTrim,
                    translatedText = outTrim,
                    sourceLang = sourceLang.name,
                    targetLang = targetLang.name,
                    timestampMs = System.currentTimeMillis(),
                )
            )
        }
        writeList(KEY_STARRED, current)
        return current
    }

    fun removeStarred(id: String): List<SavedTranslation> {
        val current = getStarred().filterNot { it.id == id }
        writeList(KEY_STARRED, current)
        return current
    }

    private fun readList(key: String): List<SavedTranslation> {
        val raw = prefs.getString(key, null) ?: return emptyList()
        return try {
            val arr = JSONArray(raw)
            buildList {
                for (i in 0 until arr.length()) {
                    val obj = arr.getJSONObject(i)
                    add(
                        SavedTranslation(
                            id = obj.getString("id"),
                            sourceText = obj.getString("sourceText"),
                            translatedText = obj.getString("translatedText"),
                            sourceLang = obj.getString("sourceLang"),
                            targetLang = obj.getString("targetLang"),
                            timestampMs = obj.optLong("timestampMs", 0L),
                        )
                    )
                }
            }
        } catch (_: Exception) {
            emptyList()
        }
    }

    private fun writeList(key: String, items: List<SavedTranslation>) {
        val arr = JSONArray()
        items.forEach { item ->
            arr.put(
                JSONObject().apply {
                    put("id", item.id)
                    put("sourceText", item.sourceText)
                    put("translatedText", item.translatedText)
                    put("sourceLang", item.sourceLang)
                    put("targetLang", item.targetLang)
                    put("timestampMs", item.timestampMs)
                }
            )
        }
        prefs.edit().putString(key, arr.toString()).apply()
    }

    companion object {
        private const val PREFS_NAME = "myanglish_translator_prefs"
        private const val KEY_HISTORY = "translation_history"
        private const val KEY_STARRED = "starred_translations"
        private const val MAX_HISTORY = 30
    }
}
