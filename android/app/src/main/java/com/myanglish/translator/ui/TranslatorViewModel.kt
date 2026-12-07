package com.myanglish.translator.ui

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.myanglish.translator.data.SavedTranslation
import com.myanglish.translator.data.TranslatorRepository
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import uniffi.myanglish_core.SourceLanguage
import uniffi.myanglish_core.TargetLanguage
import uniffi.myanglish_core.TranslatedToken

enum class SavedSheetTab {
    HISTORY,
    STARRED,
}

data class TranslatorUiState(
    val isReady: Boolean = false,
    val inputText: String = "",
    val sourceLanguage: SourceLanguage = SourceLanguage.AUTO,
    val targetLanguage: TargetLanguage? = null,
    val resolvedSource: SourceLanguage = SourceLanguage.MYANGLISH,
    val resolvedTarget: TargetLanguage = TargetLanguage.MYANMAR,
    val translatedText: String = "",
    val tokens: List<TranslatedToken> = emptyList(),
    val isTranslating: Boolean = false,
    val history: List<SavedTranslation> = emptyList(),
    val starred: List<SavedTranslation> = emptyList(),
    val sheetTab: SavedSheetTab? = null,
) {
    val isCurrentStarred: Boolean
        get() {
            val trimmed = inputText.trim()
            if (trimmed.isEmpty() || translatedText.isBlank()) return false
            val id = "${trimmed}__${resolvedTarget.name}"
            return starred.any { it.id == id }
        }
}

class TranslatorViewModel(application: Application) : AndroidViewModel(application) {

    private val repository = TranslatorRepository(application)

    private val _uiState = MutableStateFlow(
        TranslatorUiState(
            history = repository.getHistory(),
            starred = repository.getStarred(),
        )
    )
    val uiState: StateFlow<TranslatorUiState> = _uiState.asStateFlow()

    private var translateJob: Job? = null

    init {
        viewModelScope.launch {
            repository.ensureInitialized()
            _uiState.update { it.copy(isReady = true) }
        }
    }

    fun onInputChange(newText: String) {
        _uiState.update { it.copy(inputText = newText) }
        scheduleTranslation(newText, _uiState.value.sourceLanguage, _uiState.value.targetLanguage, debounceMs = 80L)
    }

    fun clearInput() {
        translateJob?.cancel()
        _uiState.update {
            it.copy(
                inputText = "",
                translatedText = "",
                tokens = emptyList(),
                isTranslating = false,
            )
        }
    }

    fun applySample(sample: String) {
        _uiState.update { it.copy(inputText = sample) }
        scheduleTranslation(sample, _uiState.value.sourceLanguage, _uiState.value.targetLanguage, debounceMs = 0L, saveHistory = true)
    }

    fun selectSourceLanguage(source: SourceLanguage) {
        val nextTarget: TargetLanguage? = when (source) {
            SourceLanguage.AUTO -> null
            SourceLanguage.MYANGLISH -> TargetLanguage.MYANMAR
            SourceLanguage.MYANMAR -> TargetLanguage.MYANGLISH
        }
        _uiState.update {
            it.copy(
                sourceLanguage = source,
                targetLanguage = nextTarget,
            )
        }
        if (_uiState.value.inputText.isNotBlank()) {
            scheduleTranslation(_uiState.value.inputText, source, nextTarget, debounceMs = 0L)
        }
    }

    fun swapLanguages() {
        val cur = _uiState.value
        val newSource = when (cur.resolvedTarget) {
            TargetLanguage.MYANMAR -> SourceLanguage.MYANMAR
            TargetLanguage.MYANGLISH -> SourceLanguage.MYANGLISH
        }
        val newTarget = when (newSource) {
            SourceLanguage.MYANMAR -> TargetLanguage.MYANGLISH
            SourceLanguage.MYANGLISH -> TargetLanguage.MYANMAR
            SourceLanguage.AUTO -> null
        }
        val nextInput = if (cur.translatedText.isNotBlank()) cur.translatedText else cur.inputText

        _uiState.update {
            it.copy(
                sourceLanguage = newSource,
                targetLanguage = newTarget,
                inputText = nextInput,
            )
        }
        if (nextInput.isNotBlank()) {
            scheduleTranslation(nextInput, newSource, newTarget, debounceMs = 0L)
        }
    }

    fun selectTokenAlternative(tokenIndex: Int, replacement: String) {
        val currentTokens = _uiState.value.tokens
        if (tokenIndex !in currentTokens.indices) return

        val updated = currentTokens.toMutableList()
        val old = updated[tokenIndex]
        if (old.text == replacement) return
        updated[tokenIndex] = old.copy(text = replacement)

        val rebuilt = renderTokens(updated)
        _uiState.update {
            it.copy(
                tokens = updated,
                translatedText = rebuilt,
            )
        }
    }

    fun recordCurrentToHistory() {
        val cur = _uiState.value
        if (cur.inputText.isBlank() || cur.translatedText.isBlank()) return
        val updated = repository.recordHistory(
            cur.inputText,
            cur.translatedText,
            cur.resolvedSource,
            cur.resolvedTarget,
        )
        _uiState.update { it.copy(history = updated) }
    }

    fun toggleStarCurrent() {
        val cur = _uiState.value
        if (cur.inputText.isBlank() || cur.translatedText.isBlank()) return
        val updated = repository.toggleStarred(
            cur.inputText,
            cur.translatedText,
            cur.resolvedSource,
            cur.resolvedTarget,
        )
        _uiState.update { it.copy(starred = updated) }
    }

    fun openSheet(tab: SavedSheetTab) {
        _uiState.update { it.copy(sheetTab = tab) }
    }

    fun closeSheet() {
        _uiState.update { it.copy(sheetTab = null) }
    }

    fun clearHistory() {
        val cleared = repository.clearHistory()
        _uiState.update { it.copy(history = cleared) }
    }

    fun removeStarred(id: String) {
        val updated = repository.removeStarred(id)
        _uiState.update { it.copy(starred = updated) }
    }

    fun loadSaved(item: SavedTranslation) {
        val src = runCatching { SourceLanguage.valueOf(item.sourceLang) }
            .getOrDefault(SourceLanguage.AUTO)
        val tgt = runCatching { TargetLanguage.valueOf(item.targetLang) }
            .getOrNull()
        _uiState.update {
            it.copy(
                sheetTab = null,
                sourceLanguage = src,
                targetLanguage = tgt,
                inputText = item.sourceText,
            )
        }
        scheduleTranslation(item.sourceText, src, tgt, debounceMs = 0L)
    }

    private fun scheduleTranslation(
        text: String,
        source: SourceLanguage,
        target: TargetLanguage?,
        debounceMs: Long,
        saveHistory: Boolean = false,
    ) {
        translateJob?.cancel()
        if (text.isBlank()) {
            _uiState.update {
                it.copy(translatedText = "", tokens = emptyList(), isTranslating = false)
            }
            return
        }

        translateJob = viewModelScope.launch {
            _uiState.update { it.copy(isTranslating = true) }
            if (debounceMs > 0) {
                delay(debounceMs)
            }
            val result = repository.translate(text, source, target)
            val updatedHistory = if (saveHistory && result.translatedText.isNotBlank()) {
                repository.recordHistory(
                    text,
                    result.translatedText,
                    result.resolvedSource,
                    result.resolvedTarget,
                )
            } else {
                _uiState.value.history
            }
            _uiState.update {
                it.copy(
                    translatedText = result.translatedText,
                    resolvedSource = result.resolvedSource,
                    resolvedTarget = result.resolvedTarget,
                    tokens = result.tokens,
                    isTranslating = false,
                    history = updatedHistory,
                )
            }
        }
    }

    private fun renderTokens(tokens: List<TranslatedToken>): String {
        val sb = StringBuilder()
        for (tok in tokens) {
            sb.append(tok.leadingSeparator)
            sb.append(tok.text)
            sb.append(tok.trailingSeparator)
        }
        return sb.toString()
    }
}
