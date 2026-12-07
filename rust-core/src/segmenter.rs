use std::collections::HashMap;

use crate::lexicon::Lexicon;
use crate::personal::PersonalStore;
use crate::phonetic::{generate_syllables, triggers_sandhi_context};

#[derive(Clone, Debug)]
struct Beam {
    text: String,
    last_word: String,
    score: i64,
    syllable_count: usize,
}

/// Segment an unspaced Myanglish string (e.g. "naykaunglar", "mashibu", "8b")
/// into top-scoring Myanmar Unicode phrases using beam search over phonetic syllables,
/// lexicon frequencies, bigram transitions, sandhi context, and personal history.
pub fn segment_unspaced(
    token_lower: &str,
    prev_context: &str,
    lexicon: &Lexicon,
    personal: &PersonalStore,
    max_results: usize,
) -> Vec<(String, i64)> {
    let n = token_lower.len();
    if n == 0
        || n > 40
        || !token_lower
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    {
        return Vec::new();
    }

    let mut beams_at: Vec<Vec<Beam>> = vec![Vec::new(); n + 1];
    beams_at[0].push(Beam {
        text: String::new(),
        last_word: prev_context.to_string(),
        score: 0,
        syllable_count: 0,
    });

    const BEAM_WIDTH: usize = 8;
    const STEP_COST: i64 = -7000;

    for i in 0..n {
        if beams_at[i].is_empty() {
            continue;
        }
        let current_beams = beams_at[i].clone();
        let any_sandhi = current_beams
            .iter()
            .any(|b| triggers_sandhi_context(&b.last_word));

        let max_end = (i + 10).min(n);
        for j in (i + 1)..=max_end {
            let sub = &token_lower[i..j];
            let is_final_span = j == n;
            let mut local_cands: Vec<(String, i64)> = Vec::new();

            // Multi-char or digit slang shortcuts inside DP
            if sub.len() >= 2 || sub.bytes().all(|b| b.is_ascii_digit()) {
                for &(mm, boost) in lexicon.slang_exact(sub) {
                    local_cands.push((mm.to_string(), (boost as i64 / 2) + 800));
                }
            }

            if sub.bytes().all(|b| b.is_ascii_lowercase()) {
                let phon = generate_syllables(sub, is_final_span, any_sandhi);
                for p in phon.into_iter().take(12) {
                    let freq = lexicon.word_freq(&p.myanmar) as i64;
                    let personal_boost = personal.word_boost(sub, &p.myanmar) / 3;
                    let phonetic_adj = (p.phonetic_score as i64 - 180) * 18;
                    let freq_score = if freq > 0 { freq / 2 + 1000 } else { -4500 };
                    let s = phonetic_adj + freq_score + personal_boost;
                    local_cands.push((p.myanmar, s));
                }
            }

            if local_cands.is_empty() {
                continue;
            }

            local_cands.sort_by(|a, b| b.1.cmp(&a.1));
            local_cands.dedup_by(|a, b| a.0 == b.0);
            local_cands.truncate(6);

            for beam in &current_beams {
                for (word, base_score) in &local_cands {
                    let bigram = if beam.last_word.is_empty() {
                        0
                    } else {
                        (lexicon.bigram_boost(&beam.last_word, word) as i64)
                            + personal.bigram_boost(&beam.last_word, word)
                    };
                    let span_bonus = (sub.len() as i64) * 240;
                    let new_score = beam.score + base_score + bigram + span_bonus + STEP_COST;
                    let mut new_text = beam.text.clone();
                    new_text.push_str(word);

                    beams_at[j].push(Beam {
                        text: new_text,
                        last_word: word.clone(),
                        score: new_score,
                        syllable_count: beam.syllable_count + 1,
                    });
                }
            }
        }

        if i + 1 <= n && beams_at[i + 1].len() > BEAM_WIDTH {
            prune_beams(&mut beams_at[i + 1], BEAM_WIDTH);
        }
    }

    if beams_at[n].is_empty() {
        return Vec::new();
    }
    prune_beams(&mut beams_at[n], max_results * 2);

    let mut dedup: HashMap<String, i64> = HashMap::new();
    for b in beams_at.pop().unwrap_or_default() {
        let full_freq = lexicon.word_freq(&b.text) as i64;
        let final_score = 12_000 + b.score + if full_freq > 0 { full_freq / 2 + 1200 } else { 0 };
        dedup
            .entry(b.text)
            .and_modify(|s| {
                if final_score > *s {
                    *s = final_score;
                }
            })
            .or_insert(final_score);
    }

    let mut out: Vec<(String, i64)> = dedup.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out.truncate(max_results);
    out
}

fn prune_beams(beams: &mut Vec<Beam>, width: usize) {
    beams.sort_by(|a, b| b.score.cmp(&a.score));
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut kept = Vec::with_capacity(width);
    for b in beams.drain(..) {
        let count = seen.entry(b.text.clone()).or_insert(0);
        if *count == 0 {
            *count += 1;
            kept.push(b);
            if kept.len() >= width {
                break;
            }
        }
    }
    *beams = kept;
}
