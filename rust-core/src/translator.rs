use std::collections::{HashMap, HashSet};

use crate::lexicon::{normalize_myanmar_nfc, EnglishTier, Lexicon};
use crate::personal::PersonalStore;
use crate::phonetic::{generate_syllables, triggers_sandhi_context};
use crate::reverse_phonetic::romanize_myanmar;
use crate::segmenter::segment_unspaced;

#[derive(uniffi::Enum, Copy, Clone, Debug, PartialEq, Eq)]
pub enum SourceLanguage {
    Auto,
    Myanglish,
    Myanmar,
}

#[derive(uniffi::Enum, Copy, Clone, Debug, PartialEq, Eq)]
pub enum TargetLanguage {
    Myanmar,
    Myanglish,
}

#[derive(uniffi::Enum, Copy, Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Translated,
    English,
    Passthrough,
    LineBreak,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct TranslatedToken {
    pub source: String,
    pub text: String,
    pub alternatives: Vec<String>,
    pub leading_separator: String,
    pub trailing_separator: String,
    pub kind: TokenKind,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct TranslationResult {
    pub translated_text: String,
    pub resolved_source: SourceLanguage,
    pub resolved_target: TargetLanguage,
    pub tokens: Vec<TranslatedToken>,
}

fn contains_myanmar_script(text: &str) -> bool {
    text.chars()
        .any(|c| matches!(c as u32, 0x1000..=0x109F | 0xAA60..=0xAA7F | 0xA9E0..=0xA9FF))
}

fn count_scripts(text: &str) -> (usize, usize) {
    let mut mm = 0usize;
    let mut latin = 0usize;
    for c in text.chars() {
        if matches!(c as u32, 0x1000..=0x109F | 0xAA60..=0xAA7F | 0xA9E0..=0xA9FF) {
            mm += 1;
        } else if c.is_ascii_alphabetic() {
            latin += 1;
        }
    }
    (mm, latin)
}

fn is_all_caps_acronym(core: &str) -> bool {
    core.len() >= 2
        && core.bytes().any(|b| b.is_ascii_uppercase())
        && core
            .bytes()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
}

fn is_token_punct(c: char) -> bool {
    matches!(
        c,
        '.' | ',' | '!' | '?' | ';' | ':' | '\'' | '"' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | '…'
    )
}

fn split_token_affixes(token: &str) -> (&str, &str, &str) {
    let start = token
        .char_indices()
        .find(|&(_, c)| !is_token_punct(c))
        .map(|(idx, _)| idx)
        .unwrap_or(token.len());
    if start == token.len() {
        return (token, "", "");
    }
    let end = token
        .char_indices()
        .rev()
        .find(|&(_, c)| !is_token_punct(c))
        .map(|(idx, c)| idx + c.len_utf8())
        .unwrap_or(start);
    (&token[..start], &token[start..end], &token[end..])
}

fn curated_myanmar_override(myanmar: &str) -> Option<(&'static str, &'static [&'static str])> {
    match myanmar {
        "မင်္ဂလာပါ" => Some(("mingalaba", &["mingalarpar", "mglp"])),
        "နေကောင်းလား" => Some(("nay kaung lar", &["naykaunglar", "nkl"])),
        "နေကောင်းတယ်" => Some(("nay kaung tal", &["naykaungtal", "nkt"])),
        "နေကောင်းပါတယ်" => Some(("nay kaung par tal", &["naykaungpartal"])),
        "ကျေးဇူးတင်ပါတယ်" => Some(("kyay zu tin par tal", &["kyzt"])),
        "ကျေးဇူးပါ" => Some(("kyay zu par", &["kyzp"])),
        "ကျေးဇူး" => Some(("kyay zu", &["kyz"])),
        "ပြီးပြီ" => Some(("pyi bi", &["pbi", "pb", "pp"])),
        "ပြီးပြီလား" => Some(("pyi bi lar", &["pbl", "pblr"])),
        "စားပြီးပြီလား" => Some(("sar pyi bi lar", &["sarpbilar"])),
        "အဆင်ပြေလား" => Some(("a sin pyay lar", &["asinpyaylar"])),
        "ကိစ္စမရှိဘူး" => Some(("keik sa ma shi buu", &["keiksamashibu"])),
        "အင်္ဂလိပ်" => Some(("engaleik", &["in ga leik"])),
        "မုန့်ဟင်းခါး" => Some(("mohinga", &["mont hin khar"])),
        "ရန်ကုန်" => Some(("yangon", &["ygn"])),
        "မန္တလေး" => Some(("mandalay", &["mdy"])),
        "နေပြည်တော်" => Some(("nay pyi taw", &["npt"])),
        "ပြင်ဦးလွင်" => Some(("pyin oo lwin", &["pol"])),
        "မြန်မာ" => Some(("myanmar", &["mm"])),
        _ => None,
    }
}

pub struct TranslatorCore {
    lexicon: Lexicon,
    empty_personal: PersonalStore,
    slang_by_myanmar: HashMap<String, Vec<String>>,
}

impl TranslatorCore {
    pub fn load() -> Self {
        let lexicon = Lexicon::load_embedded();
        let mut grouped: HashMap<String, Vec<(String, u32)>> = HashMap::new();
        for (latin, mm, boost) in lexicon.iter_slang() {
            if !latin.is_empty()
                && latin
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b' ')
            {
                let norm = normalize_myanmar_nfc(mm).into_owned();
                grouped
                    .entry(norm)
                    .or_default()
                    .push((latin.to_string(), boost));
            }
        }
        let mut slang_by_myanmar = HashMap::with_capacity(grouped.len());
        for (mm, mut list) in grouped {
            list.sort_by(|a, b| b.1.cmp(&a.1));
            let mut seen = HashSet::new();
            let strs = list
                .into_iter()
                .map(|(k, _)| k)
                .filter(|k| seen.insert(k.clone()))
                .collect();
            slang_by_myanmar.insert(mm, strs);
        }

        Self {
            lexicon,
            empty_personal: PersonalStore::open(""),
            slang_by_myanmar,
        }
    }

    pub fn translate(
        &self,
        text: &str,
        source: SourceLanguage,
        target: Option<TargetLanguage>,
    ) -> TranslationResult {
        if text.trim().is_empty() {
            let (resolved_source, resolved_target) = match source {
                SourceLanguage::Myanmar => (SourceLanguage::Myanmar, TargetLanguage::Myanglish),
                _ => (SourceLanguage::Myanglish, TargetLanguage::Myanmar),
            };
            return TranslationResult {
                translated_text: String::new(),
                resolved_source,
                resolved_target,
                tokens: Vec::new(),
            };
        }

        let (resolved_source, resolved_target) = self.resolve_direction(text, source, target);

        let tokens = match resolved_target {
            TargetLanguage::Myanmar => self.translate_to_myanmar(text),
            TargetLanguage::Myanglish => self.translate_to_myanglish(text),
        };

        let translated_text = render_tokens(&tokens);

        TranslationResult {
            translated_text,
            resolved_source,
            resolved_target,
            tokens,
        }
    }

    fn resolve_direction(
        &self,
        text: &str,
        source: SourceLanguage,
        target: Option<TargetLanguage>,
    ) -> (SourceLanguage, TargetLanguage) {
        if let Some(t) = target {
            let s = match source {
                SourceLanguage::Auto => match t {
                    TargetLanguage::Myanmar => SourceLanguage::Myanglish,
                    TargetLanguage::Myanglish => SourceLanguage::Myanmar,
                },
                explicit => explicit,
            };
            return (s, t);
        }

        match source {
            SourceLanguage::Myanglish => (SourceLanguage::Myanglish, TargetLanguage::Myanmar),
            SourceLanguage::Myanmar => (SourceLanguage::Myanmar, TargetLanguage::Myanglish),
            SourceLanguage::Auto => {
                let (mm_count, latin_count) = count_scripts(text);
                if mm_count == 0 || latin_count > mm_count {
                    (SourceLanguage::Myanglish, TargetLanguage::Myanmar)
                } else {
                    (SourceLanguage::Myanmar, TargetLanguage::Myanglish)
                }
            }
        }
    }

    fn translate_to_myanmar(&self, input: &str) -> Vec<TranslatedToken> {
        let normalized_input = input.replace("\r\n", "\n");
        let lines: Vec<&str> = normalized_input.split('\n').collect();
        let mut raw_tokens: Vec<TranslatedToken> = Vec::new();

        for (line_idx, line) in lines.iter().enumerate() {
            if line_idx > 0 {
                raw_tokens.push(TranslatedToken {
                    source: "\n".to_string(),
                    text: "\n".to_string(),
                    alternatives: Vec::new(),
                    leading_separator: String::new(),
                    trailing_separator: String::new(),
                    kind: TokenKind::LineBreak,
                });
            }

            let mut prev_mm = String::new();
            for raw_part in line.split_whitespace() {
                if contains_myanmar_script(raw_part) {
                    let norm_mm = normalize_myanmar_nfc(raw_part).into_owned();
                    prev_mm = norm_mm.clone();
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: norm_mm,
                        alternatives: Vec::new(),
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::Passthrough,
                    });
                    continue;
                }

                let (prefix, core, suffix) = split_token_affixes(raw_part);
                let is_ascii_word =
                    !core.is_empty() && core.bytes().all(|b| b.is_ascii_alphanumeric());

                if !is_ascii_word {
                    prev_mm.clear();
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: raw_part.to_string(),
                        alternatives: Vec::new(),
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::Passthrough,
                    });
                    continue;
                }

                let core_lower = core.to_ascii_lowercase();
                let en_tier = self.lexicon.english_tier(&core_lower);

                if is_all_caps_acronym(core) || en_tier == EnglishTier::Strong {
                    prev_mm.clear();
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: raw_part.to_string(),
                        alternatives: Vec::new(),
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::English,
                    });
                    continue;
                }

                let has_creaky_marker = suffix.starts_with('\'') || suffix.starts_with('`');
                let mut candidates = self.rank_myanmar_candidates(
                    &core_lower,
                    &prev_mm,
                    has_creaky_marker,
                );

                if candidates.is_empty() {
                    prev_mm.clear();
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: raw_part.to_string(),
                        alternatives: Vec::new(),
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::English,
                    });
                    continue;
                }

                let chosen = candidates[0].clone();
                if en_tier == EnglishTier::Ambiguous && !candidates.iter().any(|c| c == core) {
                    candidates.push(core.to_string());
                }
                candidates.truncate(5);

                let effective_suffix = if has_creaky_marker && chosen.contains('\u{1037}') {
                    let mut chars = suffix.chars();
                    chars.next();
                    chars.as_str()
                } else {
                    suffix
                };

                prev_mm = chosen.clone();
                raw_tokens.push(TranslatedToken {
                    source: raw_part.to_string(),
                    text: chosen,
                    alternatives: if candidates.len() > 1 {
                        candidates
                    } else {
                        Vec::new()
                    },
                    leading_separator: prefix.to_string(),
                    trailing_separator: effective_suffix.to_string(),
                    kind: TokenKind::Translated,
                });
            }
        }

        assign_myanmar_separators(&mut raw_tokens);
        raw_tokens
    }

    fn rank_myanmar_candidates(
        &self,
        core_lower: &str,
        prev_mm: &str,
        has_creaky_marker: bool,
    ) -> Vec<String> {
        let mut scored: HashMap<String, i64> = HashMap::new();
        let mut insert_cand = |mm: String, score: i64| {
            scored
                .entry(mm)
                .and_modify(|s| {
                    if score > *s {
                        *s = score;
                    }
                })
                .or_insert(score);
        };

        for &(mm, boost) in self.lexicon.slang_exact(core_lower) {
            let bigram = self.lexicon.bigram_boost(prev_mm, mm) as i64 * 2;
            let creaky_bonus = if has_creaky_marker && mm.contains('\u{1037}') {
                4_000
            } else {
                0
            };
            insert_cand(mm.to_string(), boost as i64 + 5_500 + bigram + creaky_bonus);
        }

        let sandhi = triggers_sandhi_context(prev_mm);
        for p in generate_syllables(core_lower, true, sandhi) {
            let freq = self.lexicon.word_freq(&p.myanmar) as i64;
            if freq == 0 && p.phonetic_score < 188 {
                continue;
            }
            let bigram = self.lexicon.bigram_boost(prev_mm, &p.myanmar) as i64 * 2;
            let known = if freq > 0 { 3500 } else { 0 };
            let creaky_bonus = if has_creaky_marker && p.myanmar.contains('\u{1037}') {
                4_500
            } else {
                0
            };
            let s = (p.phonetic_score as i64 * 15) + freq + known + bigram + creaky_bonus;
            insert_cand(p.myanmar, s);
        }

        if core_lower.len() >= 4 {
            for (phrase, dp_score) in
                segment_unspaced(core_lower, prev_mm, &self.lexicon, &self.empty_personal, 4)
            {
                if dp_score < 6_000 {
                    continue;
                }
                insert_cand(phrase, dp_score);
            }
        }

        let mut ranked: Vec<(String, i64)> = scored.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.into_iter().map(|(w, _)| w).collect()
    }

    fn translate_to_myanglish(&self, input: &str) -> Vec<TranslatedToken> {
        let normalized_input = input.replace("\r\n", "\n");
        let lines: Vec<&str> = normalized_input.split('\n').collect();
        let mut raw_tokens: Vec<TranslatedToken> = Vec::new();

        for (line_idx, line) in lines.iter().enumerate() {
            if line_idx > 0 {
                raw_tokens.push(TranslatedToken {
                    source: "\n".to_string(),
                    text: "\n".to_string(),
                    alternatives: Vec::new(),
                    leading_separator: String::new(),
                    trailing_separator: String::new(),
                    kind: TokenKind::LineBreak,
                });
            }

            for raw_part in line.split_whitespace() {
                if !contains_myanmar_script(raw_part) {
                    let kind = if raw_part.bytes().any(|b| b.is_ascii_alphabetic()) {
                        TokenKind::English
                    } else {
                        TokenKind::Passthrough
                    };
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: raw_part.to_string(),
                        alternatives: Vec::new(),
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind,
                    });
                    continue;
                }

                let norm_mm = normalize_myanmar_nfc(raw_part).into_owned();
                if let Some((prim, alts)) = curated_myanmar_override(&norm_mm) {
                    let mut all_alts = vec![prim.to_string()];
                    for &a in alts {
                        if !all_alts.iter().any(|x| x == a) {
                            all_alts.push(a.to_string());
                        }
                    }
                    raw_tokens.push(TranslatedToken {
                        source: raw_part.to_string(),
                        text: prim.to_string(),
                        alternatives: if all_alts.len() > 1 {
                            all_alts
                        } else {
                            Vec::new()
                        },
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::Translated,
                    });
                    continue;
                }

                let rev = romanize_myanmar(&norm_mm);
                for syl in rev.syllables {
                    let is_myanmar_syl = contains_myanmar_script(&syl.myanmar_display);
                    if !is_myanmar_syl {
                        let kind = if syl.primary.bytes().any(|b| b.is_ascii_alphabetic()) {
                            TokenKind::English
                        } else {
                            TokenKind::Passthrough
                        };
                        raw_tokens.push(TranslatedToken {
                            source: syl.myanmar_display,
                            text: syl.primary,
                            alternatives: Vec::new(),
                            leading_separator: String::new(),
                            trailing_separator: String::new(),
                            kind,
                        });
                        continue;
                    }

                    let mut alts = Vec::new();
                    let mut seen = HashSet::new();
                    if !syl.primary.is_empty() && seen.insert(syl.primary.clone()) {
                        alts.push(syl.primary.clone());
                    }
                    for v in syl.variants {
                        if seen.insert(v.clone()) {
                            alts.push(v);
                        }
                    }
                    if let Some(slang_list) = self.slang_by_myanmar.get(&syl.myanmar_display) {
                        for s in slang_list.iter().take(2) {
                            if seen.insert(s.clone()) {
                                alts.push(s.clone());
                            }
                        }
                    }
                    alts.truncate(5);

                    raw_tokens.push(TranslatedToken {
                        source: syl.myanmar_display,
                        text: syl.primary,
                        alternatives: if alts.len() > 1 { alts } else { Vec::new() },
                        leading_separator: String::new(),
                        trailing_separator: String::new(),
                        kind: TokenKind::Translated,
                    });
                }
            }
        }

        assign_myanglish_separators(&mut raw_tokens);
        raw_tokens
    }
}

fn assign_myanmar_separators(tokens: &mut [TranslatedToken]) {
    for i in 0..tokens.len() {
        if tokens[i].kind == TokenKind::LineBreak {
            continue;
        }
        if i + 1 >= tokens.len() || tokens[i + 1].kind == TokenKind::LineBreak {
            continue;
        }

        let curr_is_mm = contains_myanmar_script(&tokens[i].text);
        let next_is_mm = contains_myanmar_script(&tokens[i + 1].text);
        let curr_has_trailing = !tokens[i].trailing_separator.is_empty();
        let next_has_leading = !tokens[i + 1].leading_separator.is_empty();

        let both_passthrough_mm =
            tokens[i].kind == TokenKind::Passthrough && tokens[i + 1].kind == TokenKind::Passthrough;

        let needs_space = curr_has_trailing
            || next_has_leading
            || !curr_is_mm
            || !next_is_mm
            || both_passthrough_mm;

        if needs_space {
            tokens[i].trailing_separator.push(' ');
        }
    }
}

fn assign_myanglish_separators(tokens: &mut [TranslatedToken]) {
    for i in 0..tokens.len() {
        if tokens[i].kind == TokenKind::LineBreak {
            continue;
        }
        if i + 1 >= tokens.len() || tokens[i + 1].kind == TokenKind::LineBreak {
            continue;
        }
        let next_is_punct = matches!(
            tokens[i + 1].text.as_str(),
            "." | "," | "!" | "?" | ";" | ":"
        );
        if !next_is_punct {
            tokens[i].trailing_separator.push(' ');
        }
    }
}

pub fn render_tokens(tokens: &[TranslatedToken]) -> String {
    let mut out = String::new();
    for tok in tokens {
        out.push_str(&tok.leading_separator);
        out.push_str(&tok.text);
        out.push_str(&tok.trailing_separator);
    }
    out
}
