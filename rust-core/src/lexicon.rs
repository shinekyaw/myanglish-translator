use std::borrow::Cow;
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum EnglishTier {
    Strong,
    Ambiguous,
    None,
}

/// Normalize Myanmar asat+dot-below ordering (`\u{103A}\u{1037}`) to Unicode NFC (`\u{1037}\u{103A}`).
pub fn normalize_myanmar_nfc(input: &str) -> Cow<'_, str> {
    if !input.contains("\u{103A}\u{1037}") {
        Cow::Borrowed(input)
    } else {
        Cow::Owned(input.replace("\u{103A}\u{1037}", "\u{1037}\u{103A}"))
    }
}

/// Embedded offline Myanmar lexicon, bigrams, chat slang, and English loanword lists.
pub struct Lexicon {
    word_freqs: HashMap<&'static str, u32>,
    bigrams: HashMap<(&'static str, &'static str), u32>,
    slang: HashMap<&'static str, Vec<(&'static str, u32)>>,
    english: HashMap<&'static str, EnglishTier>,
}

impl Lexicon {
    pub fn load_embedded() -> Self {
        let mut word_freqs = HashMap::new();
        for line in include_str!("../data/myanmar_words.tsv").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((word, freq_str)) = line.split_once('\t') {
                if let Ok(freq) = freq_str.trim().parse::<u32>() {
                    word_freqs
                        .entry(word.trim())
                        .and_modify(|existing: &mut u32| {
                            if freq > *existing {
                                *existing = freq;
                            }
                        })
                        .or_insert(freq);
                }
            }
        }

        let mut bigrams = HashMap::new();
        for line in include_str!("../data/myanmar_bigrams.tsv").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split('\t');
            if let (Some(prev), Some(next), Some(score_str)) =
                (parts.next(), parts.next(), parts.next())
            {
                if let Ok(score) = score_str.trim().parse::<u32>() {
                    let prev_t = prev.trim();
                    let next_t = next.trim();
                    bigrams
                        .entry((prev_t, next_t))
                        .and_modify(|existing: &mut u32| {
                            if score > *existing {
                                *existing = score;
                            }
                        })
                        .or_insert(score);
                }
            }
        }

        let mut slang: HashMap<&'static str, Vec<(&'static str, u32)>> = HashMap::new();
        for line in include_str!("../data/slang_map.tsv").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.split('\t');
            if let (Some(key), Some(myanmar), Some(boost_str)) =
                (parts.next(), parts.next(), parts.next())
            {
                if let Ok(boost) = boost_str.trim().parse::<u32>() {
                    slang
                        .entry(key.trim())
                        .or_default()
                        .push((myanmar.trim(), boost));
                }
            }
        }
        for list in slang.values_mut() {
            list.sort_by(|a, b| b.1.cmp(&a.1));
        }

        let mut english = HashMap::new();
        for line in include_str!("../data/english_words.txt").lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((word, tier_str)) = line.split_once('\t') {
                let tier = match tier_str.trim() {
                    "1" => EnglishTier::Strong,
                    "2" => EnglishTier::Ambiguous,
                    _ => EnglishTier::None,
                };
                if tier != EnglishTier::None {
                    english.insert(word.trim(), tier);
                }
            }
        }

        Self {
            word_freqs,
            bigrams,
            slang,
            english,
        }
    }

    pub fn word_freq(&self, myanmar: &str) -> u32 {
        let norm = normalize_myanmar_nfc(myanmar);
        self.word_freqs.get(norm.as_ref()).copied().unwrap_or(0)
    }

    pub fn bigram_boost(&self, prev: &str, next: &str) -> u32 {
        let prev_n = normalize_myanmar_nfc(prev);
        let next_n = normalize_myanmar_nfc(next);
        self.bigrams
            .get(&(prev_n.as_ref(), next_n.as_ref()))
            .copied()
            .unwrap_or(0)
    }

    pub fn slang_exact(&self, key_lower: &str) -> &[(&'static str, u32)] {
        self.slang
            .get(key_lower)
            .map(|v| v.as_slice())
            .unwrap_or(&[])
    }

    pub fn slang_prefix(&self, prefix_lower: &str, limit: usize) -> Vec<(&'static str, u32)> {
        if prefix_lower.len() < 2 {
            return Vec::new();
        }
        let mut hits: Vec<(&'static str, u32)> = Vec::new();
        for (key, vals) in &self.slang {
            if key.starts_with(prefix_lower) && *key != prefix_lower {
                for &(word, boost) in vals {
                    let adjusted =
                        boost.saturating_sub(1400 + ((key.len() - prefix_lower.len()) as u32 * 120));
                    hits.push((word, adjusted));
                }
            }
        }
        hits.sort_by(|a, b| b.1.cmp(&a.1));
        hits.truncate(limit);
        hits
    }

    pub fn english_tier(&self, word_lower: &str) -> EnglishTier {
        self.english
            .get(word_lower)
            .copied()
            .unwrap_or(EnglishTier::None)
    }

    pub(crate) fn iter_slang(
        &self,
    ) -> impl Iterator<Item = (&'static str, &'static str, u32)> + '_ {
        self.slang
            .iter()
            .flat_map(|(&k, vals)| vals.iter().map(move |&(mm, boost)| (k, mm, boost)))
    }
}
