package com.myanglish.translator

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.viewModels
import com.myanglish.translator.ui.TranslatorApp
import com.myanglish.translator.ui.TranslatorViewModel
import com.myanglish.translator.ui.theme.MyanglishTranslatorTheme

class MainActivity : ComponentActivity() {

    private val viewModel: TranslatorViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            MyanglishTranslatorTheme {
                TranslatorApp(viewModel = viewModel)
            }
        }
    }
}
