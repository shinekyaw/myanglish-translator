package com.myanglish.translator.ui

import android.content.Intent
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.Image
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Clear
import androidx.compose.material.icons.filled.ContentCopy
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.material.icons.filled.DeleteOutline
import androidx.compose.material.icons.filled.DeleteSweep
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Share
import androidx.compose.material.icons.filled.Star
import androidx.compose.material.icons.filled.StarBorder
import androidx.compose.material.icons.filled.SwapHoriz
import androidx.compose.material3.AssistChip
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.LinearProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalClipboardManager
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.painterResource
import com.myanglish.translator.R
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import com.myanglish.translator.data.SavedTranslation
import kotlinx.coroutines.launch
import uniffi.myanglish_core.SourceLanguage
import uniffi.myanglish_core.TargetLanguage
import uniffi.myanglish_core.TranslatedToken

private val SAMPLE_INPUTS = listOf(
    "nay kaung lar? sar pyi bi lar",
    "မင်္ဂလာပါ နေကောင်းလား",
    "tomorrow coffee shop mar thwar mal",
    "today meeting ရှိတယ် မနက်ဖြန်မနက် office ကို PDF send ပေးပါ 😊",
)

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun TranslatorApp(viewModel: TranslatorViewModel) {
    val state by viewModel.uiState.collectAsState()
    val snackbarHostState = remember { SnackbarHostState() }
    val clipboard = LocalClipboardManager.current
    val context = LocalContext.current
    val scope = rememberCoroutineScope()

    val copyWithFeedback: (String) -> Unit = { text ->
        if (text.isNotBlank()) {
            clipboard.setText(AnnotatedString(text))
            viewModel.recordCurrentToHistory()
            scope.launch {
                snackbarHostState.currentSnackbarData?.dismiss()
                snackbarHostState.showSnackbar("Copied translation")
            }
        }
    }

    val shareText: (String) -> Unit = { text ->
        if (text.isNotBlank()) {
            viewModel.recordCurrentToHistory()
            val intent = Intent(Intent.ACTION_SEND).apply {
                type = "text/plain"
                putExtra(Intent.EXTRA_TEXT, text)
            }
            context.startActivity(Intent.createChooser(intent, "Share translation"))
        }
    }

    val pasteFromClipboard: () -> Unit = {
        val clip = clipboard.getText()?.text
        if (!clip.isNullOrBlank()) {
            viewModel.onInputChange(clip)
        } else {
            scope.launch {
                snackbarHostState.currentSnackbarData?.dismiss()
                snackbarHostState.showSnackbar("Clipboard is empty")
            }
        }
    }

    Scaffold(
        snackbarHost = { SnackbarHost(snackbarHostState) },
        topBar = {
            TopAppBar(
                title = {
                    Row(verticalAlignment = Alignment.CenterVertically) {
                        Image(
                            painter = painterResource(
                                if (isSystemInDarkTheme()) R.drawable.ic_logo_symbol_white
                                else R.drawable.ic_logo_symbol
                            ),
                            contentDescription = null,
                            modifier = Modifier.size(36.dp),
                        )
                        Spacer(Modifier.width(12.dp))
                        Column {
                            Text(
                                text = "Myanglish Translator",
                                style = MaterialTheme.typography.titleLarge,
                            )
                            Text(
                                text = "Myanglish ↔ မြန်မာ · 100% Offline",
                                style = MaterialTheme.typography.labelSmall,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                },
                actions = {
                    IconButton(onClick = { viewModel.openSheet(SavedSheetTab.HISTORY) }) {
                        Icon(Icons.Default.History, contentDescription = "History")
                    }
                    IconButton(onClick = { viewModel.openSheet(SavedSheetTab.STARRED) }) {
                        Icon(
                            imageVector = if (state.starred.isNotEmpty()) {
                                Icons.Default.Star
                            } else {
                                Icons.Default.StarBorder
                            },
                            contentDescription = "Starred translations",
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.surface,
                ),
            )
        },
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            LanguageBar(
                sourceLanguage = state.sourceLanguage,
                resolvedSource = state.resolvedSource,
                resolvedTarget = state.resolvedTarget,
                hasInput = state.inputText.isNotBlank(),
                onSelectSource = viewModel::selectSourceLanguage,
                onSwap = viewModel::swapLanguages,
            )

            SourceInputCard(
                inputText = state.inputText,
                sourceLabel = when (state.sourceLanguage) {
                    SourceLanguage.AUTO -> {
                        if (state.inputText.isBlank()) {
                            "Auto-detect"
                        } else {
                            "Detected: ${sourceDisplayName(state.resolvedSource)}"
                        }
                    }
                    else -> sourceDisplayName(state.sourceLanguage)
                },
                onInputChange = viewModel::onInputChange,
                onPaste = pasteFromClipboard,
                onClear = viewModel::clearInput,
            )

            if (state.inputText.isBlank()) {
                Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                    Text(
                        text = "Try translating",
                        style = MaterialTheme.typography.labelLarge,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                    )
                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        SAMPLE_INPUTS.forEach { sample ->
                            AssistChip(
                                onClick = { viewModel.applySample(sample) },
                                label = {
                                    Text(
                                        text = sample,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                },
                            )
                        }
                    }
                }
            } else {
                OutputTranslationCard(
                    targetLabel = targetDisplayName(state.resolvedTarget),
                    translatedText = state.translatedText,
                    tokens = state.tokens,
                    isTranslating = state.isTranslating,
                    isStarred = state.isCurrentStarred,
                    onCopy = { copyWithFeedback(state.translatedText) },
                    onShare = { shareText(state.translatedText) },
                    onToggleStar = viewModel::toggleStarCurrent,
                    onSelectAlternative = viewModel::selectTokenAlternative,
                )
            }

            Spacer(modifier = Modifier.height(16.dp))
        }
    }

    val activeSheet = state.sheetTab
    if (activeSheet != null) {
        val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
        ModalBottomSheet(
            onDismissRequest = viewModel::closeSheet,
            sheetState = sheetState,
        ) {
            SavedTranslationsSheet(
                activeTab = activeSheet,
                history = state.history,
                starred = state.starred,
                onSwitchTab = viewModel::openSheet,
                onSelect = viewModel::loadSaved,
                onClearHistory = viewModel::clearHistory,
                onRemoveStarred = viewModel::removeStarred,
                onCopy = copyWithFeedback,
            )
        }
    }
}

@Composable
private fun LanguageBar(
    sourceLanguage: SourceLanguage,
    resolvedSource: SourceLanguage,
    resolvedTarget: TargetLanguage,
    hasInput: Boolean,
    onSelectSource: (SourceLanguage) -> Unit,
    onSwap: () -> Unit,
) {
    var menuExpanded by remember { mutableStateOf(false) }

    val sourceButtonText = when (sourceLanguage) {
        SourceLanguage.AUTO -> if (hasInput) {
            "Auto (${sourceDisplayName(resolvedSource)})"
        } else {
            "Auto-detect"
        }
        SourceLanguage.MYANGLISH -> "Myanglish"
        SourceLanguage.MYANMAR -> "မြန်မာ"
    }

    Surface(
        shape = RoundedCornerShape(16.dp),
        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.7f),
        modifier = Modifier.fillMaxWidth(),
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 8.dp, vertical = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(modifier = Modifier.weight(1f)) {
                TextButton(
                    onClick = { menuExpanded = true },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = sourceButtonText,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Icon(Icons.Default.ArrowDropDown, contentDescription = "Select source language")
                }
                DropdownMenu(
                    expanded = menuExpanded,
                    onDismissRequest = { menuExpanded = false },
                ) {
                    DropdownMenuItem(
                        text = { Text("Auto-detect") },
                        onClick = {
                            menuExpanded = false
                            onSelectSource(SourceLanguage.AUTO)
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("Myanglish") },
                        onClick = {
                            menuExpanded = false
                            onSelectSource(SourceLanguage.MYANGLISH)
                        },
                    )
                    DropdownMenuItem(
                        text = { Text("မြန်မာ") },
                        onClick = {
                            menuExpanded = false
                            onSelectSource(SourceLanguage.MYANMAR)
                        },
                    )
                }
            }

            IconButton(onClick = onSwap) {
                Icon(
                    imageVector = Icons.Default.SwapHoriz,
                    contentDescription = "Swap languages",
                    tint = MaterialTheme.colorScheme.primary,
                )
            }

            Box(
                modifier = Modifier.weight(1f),
                contentAlignment = Alignment.Center,
            ) {
                TextButton(
                    onClick = onSwap,
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Text(
                        text = targetDisplayName(resolvedTarget),
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.primary,
                    )
                }
            }
        }
    }
}

@Composable
private fun SourceInputCard(
    inputText: String,
    sourceLabel: String,
    onInputChange: (String) -> Unit,
    onPaste: () -> Unit,
    onClear: () -> Unit,
) {
    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(18.dp),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.surface,
        ),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
    ) {
        Column(modifier = Modifier.padding(12.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = sourceLabel,
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    modifier = Modifier.padding(start = 4.dp),
                )
                Row(verticalAlignment = Alignment.CenterVertically) {
                    TextButton(onClick = onPaste) {
                        Icon(
                            Icons.Default.ContentPaste,
                            contentDescription = "Paste",
                            modifier = Modifier.size(16.dp),
                        )
                        Spacer(modifier = Modifier.width(4.dp))
                        Text("Paste")
                    }
                    if (inputText.isNotEmpty()) {
                        IconButton(onClick = onClear) {
                            Icon(Icons.Default.Clear, contentDescription = "Clear text")
                        }
                    }
                }
            }

            OutlinedTextField(
                value = inputText,
                onValueChange = onInputChange,
                modifier = Modifier.fillMaxWidth(),
                singleLine = false,
                minLines = 3,
                maxLines = 7,
                placeholder = {
                    Text("Enter or paste Myanglish, မြန်မာ, or mixed text…")
                },
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Default),
                colors = OutlinedTextFieldDefaults.colors(
                    focusedBorderColor = Color.Transparent,
                    unfocusedBorderColor = Color.Transparent,
                    focusedContainerColor = Color.Transparent,
                    unfocusedContainerColor = Color.Transparent,
                ),
            )
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun OutputTranslationCard(
    targetLabel: String,
    translatedText: String,
    tokens: List<TranslatedToken>,
    isTranslating: Boolean,
    isStarred: Boolean,
    onCopy: () -> Unit,
    onShare: () -> Unit,
    onToggleStar: () -> Unit,
    onSelectAlternative: (Int, String) -> Unit,
) {
    val ambiguousTokens = remember(tokens) {
        tokens.mapIndexedNotNull { index, tok ->
            if (tok.alternatives.size > 1) index to tok else null
        }
    }

    Card(
        modifier = Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(18.dp),
        colors = CardDefaults.cardColors(
            containerColor = MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.38f),
        ),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.primary.copy(alpha = 0.35f)),
    ) {
        Column(modifier = Modifier.padding(16.dp)) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = targetLabel,
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.primary,
                    fontWeight = FontWeight.SemiBold,
                )

                Row(verticalAlignment = Alignment.CenterVertically) {
                    IconButton(onClick = onToggleStar) {
                        Icon(
                            imageVector = if (isStarred) Icons.Default.Star else Icons.Default.StarBorder,
                            contentDescription = if (isStarred) "Unstar" else "Star translation",
                            tint = if (isStarred) {
                                MaterialTheme.colorScheme.secondary
                            } else {
                                MaterialTheme.colorScheme.onSurfaceVariant
                            },
                        )
                    }
                    IconButton(onClick = onCopy) {
                        Icon(
                            Icons.Default.ContentCopy,
                            contentDescription = "Copy translation",
                            tint = MaterialTheme.colorScheme.primary,
                        )
                    }
                    IconButton(onClick = onShare) {
                        Icon(
                            Icons.Default.Share,
                            contentDescription = "Share translation",
                            tint = MaterialTheme.colorScheme.primary,
                        )
                    }
                }
            }

            if (isTranslating) {
                LinearProgressIndicator(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(vertical = 4.dp),
                )
            }

            Spacer(modifier = Modifier.height(6.dp))

            SelectionContainer {
                Text(
                    text = translatedText,
                    style = MaterialTheme.typography.headlineSmall,
                    color = MaterialTheme.colorScheme.onSurface,
                )
            }

            if (ambiguousTokens.isNotEmpty()) {
                Spacer(modifier = Modifier.height(14.dp))
                HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant.copy(alpha = 0.6f))
                Spacer(modifier = Modifier.height(10.dp))
                Text(
                    text = "Tap word to swap alternatives",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Spacer(modifier = Modifier.height(8.dp))
                FlowRow(
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    ambiguousTokens.forEach { (idx, tok) ->
                        TokenAlternativeChip(
                            token = tok,
                            onSelect = { alt -> onSelectAlternative(idx, alt) },
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun TokenAlternativeChip(
    token: TranslatedToken,
    onSelect: (String) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }

    Box {
        Surface(
            modifier = Modifier.clickable { expanded = true },
            shape = RoundedCornerShape(10.dp),
            color = MaterialTheme.colorScheme.surface,
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outlineVariant),
        ) {
            Row(
                modifier = Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "${token.source} → ",
                    style = MaterialTheme.typography.labelMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    text = token.text,
                    style = MaterialTheme.typography.labelLarge,
                    color = MaterialTheme.colorScheme.primary,
                    fontWeight = FontWeight.SemiBold,
                )
                Spacer(modifier = Modifier.width(2.dp))
                Icon(
                    Icons.Default.ArrowDropDown,
                    contentDescription = "Choose alternative",
                    modifier = Modifier.size(16.dp),
                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }

        DropdownMenu(
            expanded = expanded,
            onDismissRequest = { expanded = false },
        ) {
            token.alternatives.forEach { alt ->
                DropdownMenuItem(
                    text = {
                        Text(
                            text = alt,
                            fontWeight = if (alt == token.text) FontWeight.Bold else FontWeight.Normal,
                            color = if (alt == token.text) {
                                MaterialTheme.colorScheme.primary
                            } else {
                                MaterialTheme.colorScheme.onSurface
                            },
                        )
                    },
                    onClick = {
                        expanded = false
                        onSelect(alt)
                    },
                )
            }
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
private fun SavedTranslationsSheet(
    activeTab: SavedSheetTab,
    history: List<SavedTranslation>,
    starred: List<SavedTranslation>,
    onSwitchTab: (SavedSheetTab) -> Unit,
    onSelect: (SavedTranslation) -> Unit,
    onClearHistory: () -> Unit,
    onRemoveStarred: (String) -> Unit,
    onCopy: (String) -> Unit,
) {
    val activeItems = if (activeTab == SavedSheetTab.HISTORY) history else starred

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp)
            .padding(bottom = 24.dp),
    ) {
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            SegmentedButton(
                selected = activeTab == SavedSheetTab.HISTORY,
                onClick = { onSwitchTab(SavedSheetTab.HISTORY) },
                shape = SegmentedButtonDefaults.itemShape(index = 0, count = 2),
                label = { Text("History (${history.size})") },
            )
            SegmentedButton(
                selected = activeTab == SavedSheetTab.STARRED,
                onClick = { onSwitchTab(SavedSheetTab.STARRED) },
                shape = SegmentedButtonDefaults.itemShape(index = 1, count = 2),
                label = { Text("Starred (${starred.size})") },
            )
        }

        if (activeTab == SavedSheetTab.HISTORY && history.isNotEmpty()) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.End,
            ) {
                TextButton(onClick = onClearHistory) {
                    Icon(Icons.Default.DeleteSweep, contentDescription = null, modifier = Modifier.size(16.dp))
                    Spacer(modifier = Modifier.width(4.dp))
                    Text("Clear history")
                }
            }
        } else {
            Spacer(modifier = Modifier.height(12.dp))
        }

        if (activeItems.isEmpty()) {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(vertical = 40.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = if (activeTab == SavedSheetTab.HISTORY) {
                        "Copied or shared translations appear here."
                    } else {
                        "Tap the star icon on any translation to save it offline."
                    },
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        } else {
            LazyColumn(
                modifier = Modifier.fillMaxWidth(),
                contentPadding = PaddingValues(bottom = 16.dp),
                verticalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                items(activeItems, key = { it.id }) { item ->
                    Card(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clickable { onSelect(item) },
                        shape = RoundedCornerShape(14.dp),
                        colors = CardDefaults.cardColors(
                            containerColor = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f),
                        ),
                    ) {
                        Row(
                            modifier = Modifier.padding(12.dp),
                            verticalAlignment = Alignment.Top,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Column(modifier = Modifier.weight(1f)) {
                                Text(
                                    text = item.sourceText,
                                    style = MaterialTheme.typography.bodyMedium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 2,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                Spacer(modifier = Modifier.height(4.dp))
                                Text(
                                    text = item.translatedText,
                                    style = MaterialTheme.typography.titleMedium,
                                    color = MaterialTheme.colorScheme.onSurface,
                                    maxLines = 3,
                                    overflow = TextOverflow.Ellipsis,
                                )
                            }
                            Row {
                                IconButton(onClick = { onCopy(item.translatedText) }) {
                                    Icon(
                                        Icons.Default.ContentCopy,
                                        contentDescription = "Copy",
                                        modifier = Modifier.size(18.dp),
                                    )
                                }
                                if (activeTab == SavedSheetTab.STARRED) {
                                    IconButton(onClick = { onRemoveStarred(item.id) }) {
                                        Icon(
                                            Icons.Default.DeleteOutline,
                                            contentDescription = "Remove",
                                            modifier = Modifier.size(18.dp),
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun sourceDisplayName(source: SourceLanguage): String = when (source) {
    SourceLanguage.AUTO -> "Auto"
    SourceLanguage.MYANGLISH -> "Myanglish"
    SourceLanguage.MYANMAR -> "မြန်မာ"
}

private fun targetDisplayName(target: TargetLanguage): String = when (target) {
    TargetLanguage.MYANMAR -> "မြန်မာ"
    TargetLanguage.MYANGLISH -> "Myanglish"
}
