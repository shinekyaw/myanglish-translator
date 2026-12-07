# Myanglish Translator (Myanglish ↔ Myanmar)

100% offline bidirectional **Myanglish ↔ Myanmar** sentence & paragraph translator Android app built with **Kotlin / Jetpack Compose (Material 3)** and powered by the **Rust** core (`myanglish_core` via UniFFI) in `rust-core/`, a copy of the Myanglish Keyboard engine.

## Features
- **Bidirectional Sentence & Paragraph Translation**: Translate full multi-line Myanglish messages (`nay kaung lar`, `kg`, `pbi`, mashed phrases) to Myanmar script and Myanmar script back to natural spoken Myanglish.
- **Auto-Detect + Instant `⇄` Swap**: Majority-script auto-detection with explicit Source/Target selector and one-tap swap (`⇄`) that moves the translated output into the input box.
- **Preserves English, Acronyms & Emojis**: Keeps meaningful English words (`today`, `meeting`, `coffee`, `office`), all-caps acronyms (`PDF`), unknown tokens, punctuation, newlines, and emojis intact.
- **Tap-to-Swap Word Alternatives**: Tap ambiguous words in the output card (e.g., `lar → လား / လာ`, `tal / de / tl`) to switch alternatives live.
- **Offline History & Starred**: Local offline persistence plus `Paste`, `Clear`, `Copy`, and `Share` actions with zero `INTERNET` permission.

## Build
1. Build Rust `.so` libraries and UniFFI Kotlin bindings:
   ```bash
   ./scripts/build-rust-android.sh
   ```
2. Build Android debug APK:
   ```bash
   cd android && ./gradlew assembleDebug
   ```
