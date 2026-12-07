mod lexicon;
mod myanmar_reorder;
mod personal;
mod phonetic;
mod reverse_phonetic;
mod segmenter;
mod translator;

use std::collections::HashMap;

use lexicon::{normalize_myanmar_nfc, EnglishTier, Lexicon};
use myanmar_reorder::{backspace_utf16_count, process_direct_key};
use personal::PersonalStore;
use phonetic::{generate_syllables, triggers_sandhi_context};
use segmenter::segment_unspaced;
pub use translator::{
    SourceLanguage, TargetLanguage, TokenKind, TranslatedToken, TranslationResult,
};
use translator::TranslatorCore;

uniffi::setup_scaffolding!();

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub text: String,
    pub is_english: bool,
    pub score: i64,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct DirectInputEdit {
    pub delete_before_cursor_utf16: u32,
    pub insert_text: String,
}

#[derive(uniffi::Object)]
pub struct MyanglishEngine {
    lexicon: Lexicon,
    personal: PersonalStore,
}

#[uniffi::export]
impl MyanglishEngine {
    #[uniffi::constructor]
    pub fn new(storage_dir: String) -> Self {
        Self {
            lexicon: Lexicon::load_embedded(),
            personal: PersonalStore::open(&storage_dir),
        }
    }

    /// Generate ranked candidates for the active Myanglish composing buffer.
    /// `prev_myanmar_context` is the previous Myanmar syllable/word before the buffer (for bigram reranking).
    pub fn suggest(&self, composing_latin: String, prev_myanmar_context: String) -> Vec<Candidate> {
        let raw = composing_latin.trim();
        if raw.is_empty() {
            return Vec::new();
        }
        let lower = raw.to_ascii_lowercase();
        let prev_norm = normalize_myanmar_nfc(prev_myanmar_context.trim());
        let prev = prev_norm.as_ref();
        let sandhi = triggers_sandhi_context(prev);

        // Handle space-separated multi-word composing buffer if passed as a phrase
        if lower.contains(' ') {
            return self.suggest_phrase(&lower, raw, prev);
        }

        let mut scored_myanmar: HashMap<String, i64> = HashMap::new();

        let mut insert_cand = |text: String, score: i64| {
            scored_myanmar
                .entry(text)
                .and_modify(|s| {
                    if score > *s {
                        *s = score;
                    }
                })
                .or_insert(score);
        };

        // 1. User's previously selected mappings for this exact key
        for (word, boost) in self.personal.matching_learned(&lower) {
            let bigram = self.lexicon.bigram_boost(prev, &word) as i64
                + self.personal.bigram_boost(prev, &word);
            insert_cand(word, 12000 + boost + bigram);
        }

        // 2. Exact chat slang / multi-syllable curated mappings (supports numeric slang like "3", "8b")
        for &(word, boost) in self.lexicon.slang_exact(&lower) {
            let bigram = self.lexicon.bigram_boost(prev, word) as i64
                + self.personal.bigram_boost(prev, word);
            let p_word = self.personal.word_boost(&lower, word);
            insert_cand(word.to_string(), boost as i64 + 10_000 + bigram + p_word);
        }

        // 3. Single-syllable phonetic candidates (with post-vocalic/nasal sandhi context)
        for p in generate_syllables(&lower, true, sandhi) {
            let freq = self.lexicon.word_freq(&p.myanmar) as i64;
            let bigram = self.lexicon.bigram_boost(prev, &p.myanmar) as i64
                + self.personal.bigram_boost(prev, &p.myanmar);
            let p_word = self.personal.word_boost(&lower, &p.myanmar);
            let known_bonus = if freq > 0 { 3500 } else { 0 };
            let score = (p.phonetic_score as i64 * 15) + freq + known_bonus + bigram + p_word;
            insert_cand(p.myanmar, score);
        }

        // 4. Multi-syllable DP segmenter for unspaced input ("naykaunglar", "mashibu", "8b")
        let has_digit = lower.bytes().any(|b| b.is_ascii_digit());
        if lower.len() >= 4 || (has_digit && lower.len() >= 2) {
            for (phrase, dp_score) in segment_unspaced(&lower, prev, &self.lexicon, &self.personal, 5) {
                let p_word = self.personal.word_boost(&lower, &phrase);
                insert_cand(phrase, dp_score + p_word);
            }
        }

        // 5. Prefix completions from slang/phrase map (helps while mid-word typing)
        for (word, boost) in self.lexicon.slang_prefix(&lower, 3) {
            let bigram = self.lexicon.bigram_boost(prev, word) as i64;
            insert_cand(word.to_string(), boost as i64 + 1500 + bigram);
        }

        let mut myanmar_cands: Vec<Candidate> = scored_myanmar
            .into_iter()
            .map(|(text, score)| Candidate {
                text,
                is_english: false,
                score,
            })
            .collect();
        myanmar_cands.sort_by(|a, b| b.score.cmp(&a.score));
        myanmar_cands.truncate(6);

        // Smart mixed-script English pass-through handling
        let en_tier = self.lexicon.english_tier(&lower);
        let personal_en_boost = self.personal.word_boost(&lower, raw);

        // If user explicitly learned the raw English spelling multiple times, promote it
        let user_prefers_raw = personal_en_boost > 0
            && myanmar_cands
                .first()
                .map(|top| personal_en_boost > self.personal.word_boost(&lower, &top.text))
                .unwrap_or(true);

        let raw_cand = Candidate {
            text: raw.to_string(),
            is_english: true,
            score: match en_tier {
                EnglishTier::Strong => 50_000 + personal_en_boost,
                EnglishTier::Ambiguous => 4_000 + personal_en_boost,
                EnglishTier::None => 500 + personal_en_boost,
            },
        };

        let mut final_cands: Vec<Candidate> = Vec::with_capacity(7);
        if en_tier == EnglishTier::Strong || user_prefers_raw {
            final_cands.push(raw_cand);
            final_cands.extend(myanmar_cands);
        } else if en_tier == EnglishTier::Ambiguous {
            if let Some(first) = myanmar_cands.first().cloned() {
                final_cands.push(first);
                final_cands.push(raw_cand);
                final_cands.extend(myanmar_cands.into_iter().skip(1));
            } else {
                final_cands.push(raw_cand);
            }
        } else {
            // Non-English or rare Romanized token (e.g. a name): keep top Myanmar matches first,
            // and place raw Romanized token within easy reach (slot #3 or end if fewer).
            let insert_at = myanmar_cands.len().min(2);
            final_cands.extend(myanmar_cands);
            final_cands.insert(insert_at, raw_cand);
        }

        final_cands.truncate(6);
        final_cands
    }

    /// Record a committed selection in local offline storage for adaptive ranking.
    pub fn record_selection(&self, latin: String, chosen: String, prev_myanmar_context: String) {
        let lower = latin.trim().to_ascii_lowercase();
        self.personal
            .record(&lower, &chosen, prev_myanmar_context.trim());
    }

    /// Clear all locally learned personal words and bigrams.
    pub fn clear_personal_data(&self) {
        self.personal.clear();
    }

    /// Process a key press in direct Myanmar (Bagan/Gboard-style) layout with smart reordering.
    pub fn process_direct_myanmar_key(
        &self,
        current_text_before_cursor: String,
        key: String,
    ) -> DirectInputEdit {
        let edit = process_direct_key(&current_text_before_cursor, &key);
        DirectInputEdit {
            delete_before_cursor_utf16: edit.delete_utf16,
            insert_text: edit.insert_text,
        }
    }

    /// Calculate how many UTF-16 code units to delete for a single Backspace in direct Myanmar mode.
    pub fn direct_myanmar_backspace(&self, current_text_before_cursor: String) -> u32 {
        backspace_utf16_count(&current_text_before_cursor)
    }
}

impl MyanglishEngine {
    fn suggest_phrase(&self, lower_phrase: &str, raw_phrase: &str, prev: &str) -> Vec<Candidate> {
        let mut results: Vec<Candidate> = Vec::new();
        for &(word, boost) in self.lexicon.slang_exact(lower_phrase) {
            results.push(Candidate {
                text: word.to_string(),
                is_english: false,
                score: boost as i64 + 10_000,
            });
        }

        // Token-by-token composition joined cleanly in Myanmar Unicode
        let mut joined = String::new();
        let mut ctx = prev.to_string();
        let mut total_score = 0i64;
        for part in lower_phrase.split_whitespace() {
            let sub_cands = self.suggest(part.to_string(), ctx.clone());
            if let Some(best) = sub_cands.first() {
                if best.is_english && !joined.is_empty() && !joined.ends_with(' ') {
                    joined.push(' ');
                }
                joined.push_str(&best.text);
                if best.is_english {
                    joined.push(' ');
                }
                ctx = best.text.clone();
                total_score += best.score;
            }
        }
        let joined_trimmed = joined.trim().to_string();
        if !joined_trimmed.is_empty() && !results.iter().any(|c| c.text == joined_trimmed) {
            results.push(Candidate {
                text: joined_trimmed,
                is_english: false,
                score: total_score,
            });
        }

        results.push(Candidate {
            text: raw_phrase.to_string(),
            is_english: true,
            score: 100,
        });
        results.truncate(6);
        results
    }
}

/// Bidirectional offline Myanglish <-> Myanmar sentence/paragraph translator exposed via UniFFI.
#[derive(uniffi::Object)]
pub struct TranslatorEngine {
    core: TranslatorCore,
}

#[uniffi::export]
impl TranslatorEngine {
    #[uniffi::constructor]
    pub fn new() -> Self {
        Self {
            core: TranslatorCore::load(),
        }
    }

    /// Translate full text or multi-line paragraphs between Myanglish and Myanmar.
    /// `target` is optional when `source` is `Auto` (uses majority-script auto-detection).
    pub fn translate(
        &self,
        text: String,
        source: SourceLanguage,
        target: Option<TargetLanguage>,
    ) -> TranslationResult {
        self.core.translate(&text, source, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_engine() -> MyanglishEngine {
        MyanglishEngine::new(String::new())
    }

    #[test]
    fn converts_spaced_nay_kaung_lar_with_context() {
        let engine = test_engine();

        let c1 = engine.suggest("nay".into(), "".into());
        assert_eq!(c1[0].text, "နေ");

        let c2 = engine.suggest("kaung".into(), "နေ".into());
        assert_eq!(c2[0].text, "ကောင်း");

        let c3 = engine.suggest("lar".into(), "ကောင်း".into());
        assert_eq!(c3[0].text, "လား");
    }

    #[test]
    fn converts_unspaced_phrases_via_dp_and_slang() {
        let engine = test_engine();

        let nkl = engine.suggest("naykaunglar".into(), "".into());
        assert_eq!(nkl[0].text, "နေကောင်းလား");

        let msb = engine.suggest("mashibu".into(), "".into());
        assert_eq!(msb[0].text, "မရှိဘူး");

        let thwml = engine.suggest("thwarmal".into(), "".into());
        assert_eq!(thwml[0].text, "သွားမယ်");

        // Unspaced phrases NOT in slang_map.tsv, resolved purely by DP + bigrams
        let ngathwml = engine.suggest("ngathwarmal".into(), "".into());
        assert_eq!(ngathwml[0].text, "ငါသွားမယ်");
    }

    #[test]
    fn converts_chat_shorthand() {
        let engine = test_engine();

        assert_eq!(engine.suggest("kg".into(), "".into())[0].text, "ကောင်း");
        assert_eq!(engine.suggest("pbi".into(), "".into())[0].text, "ပြီးပြီ");
        assert_eq!(engine.suggest("bello".into(), "".into())[0].text, "ဘယ်လို");
        assert_eq!(engine.suggest("tl".into(), "".into())[0].text, "တယ်");
        assert_eq!(engine.suggest("ml".into(), "".into())[0].text, "မယ်");
    }

    #[test]
    fn handles_smart_mixed_script_english() {
        let engine = test_engine();

        let coffee = engine.suggest("coffee".into(), "".into());
        assert_eq!(coffee[0].text, "coffee");
        assert!(coffee[0].is_english);

        let meeting = engine.suggest("meeting".into(), "".into());
        assert_eq!(meeting[0].text, "meeting");
        assert!(meeting[0].is_english);

        let ok = engine.suggest("ok".into(), "".into());
        assert_eq!(ok[0].text, "ok");
        assert!(ok[0].is_english);

        // Ambiguous: "pay" should keep Myanmar "ပေး" #1 and put "pay" at #2
        let pay = engine.suggest("pay".into(), "".into());
        assert_eq!(pay[0].text, "ပေး");
        assert_eq!(pay[1].text, "pay");
        assert!(pay[1].is_english);
    }

    #[test]
    fn adaptive_personal_learning_promotes_preferred_candidate() {
        let dir = std::env::temp_dir().join(format!(
            "myanglish_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let engine = MyanglishEngine::new(dir.to_string_lossy().to_string());

        // Initially "kaung" -> ကောင်း
        assert_eq!(engine.suggest("kaung".into(), "".into())[0].text, "ကောင်း");

        // User repeatedly picks "ကောင်"
        for _ in 0..8 {
            engine.record_selection("kaung".into(), "ကောင်".into(), "".into());
        }
        assert_eq!(engine.suggest("kaung".into(), "".into())[0].text, "ကောင်");

        // Persists across reload
        let reloaded = MyanglishEngine::new(dir.to_string_lossy().to_string());
        assert_eq!(reloaded.suggest("kaung".into(), "".into())[0].text, "ကောင်");

        reloaded.clear_personal_data();
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn direct_myanmar_reordering_e_vowel_and_tall_aa() {
        let engine = test_engine();

        // Typing "ေ" first inserts ZWNJ + "ေ" so standalone vowel renders cleanly
        let unbound = engine.process_direct_myanmar_key("".into(), "ေ".into());
        assert_eq!(unbound.delete_before_cursor_utf16, 0);
        assert_eq!(unbound.insert_text, "\u{200C}ေ");

        // Typing "န" after unbound "ေ" yields "နေ"
        let edit = engine.process_direct_myanmar_key("\u{200C}ေ".into(), "န".into());
        assert_eq!(edit.delete_before_cursor_utf16, 2);
        assert_eq!(edit.insert_text, "နေ");

        // Typing "ာ" after "ပ" converts to tall "ါ" -> "ပါ"
        let edit_pa = engine.process_direct_myanmar_key("ပ".into(), "ာ".into());
        assert_eq!(edit_pa.delete_before_cursor_utf16, 0);
        assert_eq!(edit_pa.insert_text, "\u{102B}");

        // Typing "ြ" into "ပါ" converts "ပါ" -> "ပြာ" (round ာ)
        let edit_pya = engine.process_direct_myanmar_key("ပ\u{102B}".into(), "\u{103C}".into());
        assert_eq!(edit_pya.delete_before_cursor_utf16, 1);
        assert_eq!(edit_pya.insert_text, "\u{103C}\u{102C}");
    }

    #[test]
    fn direct_myanmar_backspace_handles_virama_stack() {
        let engine = test_engine();
        // "မင်္ဂ" ends with "\u{1039}ဂ" -> deleting "ဂ" also cleans trailing virama "\u{1039}"
        let count = engine.direct_myanmar_backspace("မင်\u{1039}ဂ".into());
        assert_eq!(count, 2);
    }

    #[test]
    fn handles_research_medial_order_post_h_rimes_and_sandhi() {
        let engine = test_engine();

        // Unicode 16.0 medial w+h ordering: ရွှေ (NOT ရှွေ)
        let shwe = engine.suggest("shwe".into(), "".into());
        assert_eq!(shwe[0].text, "ရွှေ");

        // Tall aa with ဒွ (ဒွါ)
        let dwar = phonetic::generate_syllables("dwar", false, false);
        assert!(dwar.iter().any(|c| c.myanmar == "ဒွါး" || c.myanmar == "ဒွါ"));

        // Post-h sonorants & missing medials
        assert_eq!(engine.suggest("mhar".into(), "".into())[0].text, "မှာ");
        assert_eq!(engine.suggest("nhit".into(), "".into())[0].text, "နှစ်");
        assert_eq!(engine.suggest("lha".into(), "".into())[0].text, "လှ");
        assert_eq!(engine.suggest("ngha".into(), "".into())[0].text, "ငှား");
        assert_eq!(engine.suggest("mhyaw".into(), "".into())[0].text, "မျှော်");
        assert_eq!(engine.suggest("lyaw".into(), "".into())[0].text, "လျော်");

        // High-frequency Myanglish rimes
        assert_eq!(engine.suggest("buu".into(), "".into())[0].text, "ဘူး");
        assert_eq!(engine.suggest("loat".into(), "".into())[0].text, "လုပ်");
        assert_eq!(engine.suggest("thout".into(), "".into())[0].text, "သောက်");
        assert_eq!(engine.suggest("nout".into(), "".into())[0].text, "နောက်");
        assert_eq!(engine.suggest("nine".into(), "".into())[0].text, "နိုင်");
        assert_eq!(engine.suggest("saunt".into(), "".into())[0].text, "စောင့်");
        assert_eq!(engine.suggest("kyaite".into(), "".into())[0].text, "ကြိုက်");
        assert_eq!(engine.suggest("tawt".into(), "".into())[0].text, "တော့");
        assert_eq!(engine.suggest("lann".into(), "".into())[0].text, "လမ်း");
        assert!(engine.suggest("ko".into(), "".into()).iter().any(|c| c.text == "ကိုယ်"));

        // Voiced sandhi in context & shorthand/numeric slang
        assert_eq!(engine.suggest("dway".into(), "လူ".into())[0].text, "တွေ");
        assert_eq!(engine.suggest("do".into(), "ငါ".into())[0].text, "တို့");
        assert_eq!(engine.suggest("de".into(), "နေ".into())[0].text, "တယ်");
        assert_eq!(engine.suggest("dl".into(), "".into())[0].text, "တယ်");
        assert_eq!(engine.suggest("nt".into(), "".into())[0].text, "နဲ့");
        assert_eq!(engine.suggest("nw".into(), "".into())[0].text, "နော်");
        assert_eq!(engine.suggest("8b".into(), "".into())[0].text, "အိပ်ပြီ");
        assert_eq!(engine.suggest("3".into(), "".into())[0].text, "သုံး");

        // Expanded MIT corpus words (absent from initial 807-word baseline)
        assert!(engine.suggest("khae".into(), "".into()).iter().any(|c| c.text == "ခဲ့"));
        assert!(engine.suggest("khine".into(), "".into()).iter().any(|c| c.text == "ခိုင်"));
        assert!(engine.suggest("htoon".into(), "".into()).iter().any(|c| c.text == "ထွန်း"));
        assert!(engine.suggest("kyaung".into(), "".into()).iter().any(|c| c.text == "ကြောင့်" || c.text == "ကျောင်း"));
    }

    #[test]
    fn translator_bidirectional_paragraphs_and_token_swapping() {
        let tr = TranslatorEngine::new();

        // 1. Pure Myanglish -> Myanmar with slang, mashed phrase, and ambiguous tokens
        let nkl = tr.translate("nay kaung lar\npbi!".into(), SourceLanguage::Auto, None);
        assert_eq!(nkl.resolved_source, SourceLanguage::Myanglish);
        assert_eq!(nkl.resolved_target, TargetLanguage::Myanmar);
        assert_eq!(nkl.translated_text, "နေကောင်းလား\nပြီးပြီ!");
        assert_eq!(translator::render_tokens(&nkl.tokens), nkl.translated_text);

        // "lar" token should offer alternatives ("လား", "လာ")
        let lar_tok = nkl.tokens.iter().find(|t| t.source == "lar").unwrap();
        assert!(lar_tok.alternatives.contains(&"လား".to_string()));
        assert!(lar_tok.alternatives.contains(&"လာ".to_string()));

        // 2. Pure Myanmar -> Myanglish
        let mm = tr.translate("မင်္ဂလာပါ\nနေကောင်းလား".into(), SourceLanguage::Auto, None);
        assert_eq!(mm.resolved_source, SourceLanguage::Myanmar);
        assert_eq!(mm.resolved_target, TargetLanguage::Myanglish);
        assert_eq!(mm.translated_text, "mingalaba\nnay kaung lar");
        assert_eq!(translator::render_tokens(&mm.tokens), mm.translated_text);

        // 3. Unknown & strong English words preserved inline
        let coffee_meetup = tr.translate(
            "tomorrow coffee shop mar thwar mal".into(),
            SourceLanguage::Auto,
            None,
        );
        assert_eq!(
            coffee_meetup.translated_text,
            "tomorrow coffee shop မှာသွားမယ်"
        );

        // 4. Mixed Myanmar + English + acronyms + punctuation + emoji
        let mixed_input = "today meeting ရှိတယ်လို့ပြောထားတယ် မနက်ဖြန်မနက် office ကို PDF tel. send hte` ပေးနေပီ 😊";

        // Auto majority-script picks Myanmar -> Myanglish, resetting sandhi after spaces ("pay nay pyi")
        let auto_mixed = tr.translate(mixed_input.into(), SourceLanguage::Auto, None);
        assert_eq!(auto_mixed.resolved_target, TargetLanguage::Myanglish);
        println!("Auto Mixed -> Myanglish: {}", auto_mixed.translated_text);
        assert!(auto_mixed.translated_text.contains("today meeting"));
        assert!(auto_mixed.translated_text.contains("office"));
        assert!(auto_mixed.translated_text.contains("PDF tel. send"));
        assert!(auto_mixed.translated_text.contains("pay nay pyi 😊"));
        assert_eq!(
            translator::render_tokens(&auto_mixed.tokens),
            auto_mixed.translated_text
        );

        // Explicit Myanglish -> Myanmar normalizes tel. & hte` while preserving English & Myanmar
        let to_mm = tr.translate(
            mixed_input.into(),
            SourceLanguage::Myanglish,
            Some(TargetLanguage::Myanmar),
        );
        assert_eq!(to_mm.resolved_target, TargetLanguage::Myanmar);
        println!("Explicit Mixed -> MM: {}", to_mm.translated_text);
        assert!(to_mm.translated_text.starts_with("today meeting ရှိတယ်"));
        assert!(to_mm.translated_text.contains(" office ကို PDF တယ်. send "));
        assert!(to_mm.translated_text.contains("ထည့်ပေးနေပီ 😊"));
        assert_eq!(
            translator::render_tokens(&to_mm.tokens),
            to_mm.translated_text
        );
    }
}
