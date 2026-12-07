use std::collections::HashSet;

use crate::lexicon::normalize_myanmar_nfc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReverseSyllable {
    /// Clean display Myanmar syllable (no dangling virama).
    pub myanmar_display: String,
    /// Primary natural spoken Myanglish spelling for this syllable.
    pub primary: String,
    /// Alternative Myanglish spellings for this syllable.
    pub variants: Vec<String>,
    /// Whether this syllable triggers voiced sandhi on the following syllable.
    pub triggers_sandhi: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReverseRomanization {
    pub primary_spaced: String,
    pub primary_joined: String,
    pub variants: Vec<String>,
    pub syllables: Vec<ReverseSyllable>,
}

#[derive(Clone, Debug)]
struct ParsedSyllable {
    display: String,
    onset: String,
    rime: String,
    is_independent: bool,
    is_stacked_coda: bool,
    starts_phrase: bool,
    is_non_myanmar_token: bool,
}

fn is_consonant(c: char) -> bool {
    matches!(c as u32, 0x1000..=0x1021 | 0x103F)
}

fn is_independent_vowel_or_symbol(c: char) -> bool {
    matches!(c as u32, 0x1022..=0x102A | 0x104C..=0x104F)
}

fn is_medial(c: char) -> bool {
    matches!(c, '\u{103B}'..='\u{103E}')
}

fn is_vowel_sign(c: char) -> bool {
    matches!(
        c,
        '\u{102B}'
            | '\u{102C}'
            | '\u{102D}'
            | '\u{102E}'
            | '\u{102F}'
            | '\u{1030}'
            | '\u{1031}'
            | '\u{1032}'
            | '\u{1036}'
    )
}

fn is_tone_mark(c: char) -> bool {
    matches!(c, '\u{1037}' | '\u{1038}')
}

fn is_myanmar_digit(c: char) -> bool {
    matches!(c, '\u{1040}'..='\u{1049}')
}

fn myanmar_digit_to_ascii(c: char) -> Option<char> {
    if is_myanmar_digit(c) {
        let d = (c as u32) - 0x1040;
        char::from_digit(d, 10)
    } else {
        None
    }
}

/// Parse a Myanmar word or phrase into phonological syllables, resolving kinzi (`င်္`) and
/// stacked virama consonants (`\u{1039}`) into clean syllable codas without dangling marks.
fn parse_myanmar_syllables(input: &str) -> Vec<ParsedSyllable> {
    let norm = normalize_myanmar_nfc(input.trim());
    let chars: Vec<char> = norm.chars().collect();
    let len = chars.len();
    let mut i = 0;
    let mut out = Vec::new();
    let mut pending_onset_override: Option<char> = None;
    let mut at_boundary = true;

    while i < len {
        let c = chars[i];
        if c.is_whitespace() {
            pending_onset_override = None;
            at_boundary = true;
            i += 1;
            continue;
        }

        // Myanmar digits
        if is_myanmar_digit(c) {
            let mut raw = String::new();
            let mut ascii = String::new();
            while i < len && is_myanmar_digit(chars[i]) {
                raw.push(chars[i]);
                if let Some(d) = myanmar_digit_to_ascii(chars[i]) {
                    ascii.push(d);
                }
                i += 1;
            }
            out.push(ParsedSyllable {
                display: raw,
                onset: String::new(),
                rime: ascii,
                is_independent: true,
                is_stacked_coda: false,
                starts_phrase: at_boundary,
                is_non_myanmar_token: true,
            });
            at_boundary = true;
            continue;
        }

        // Preserve inline English / unknown Latin tokens (e.g. "wave", "kbz", "tel.", "hte`")
        if c.is_ascii_alphanumeric() {
            let mut word = String::new();
            while i < len
                && (chars[i].is_ascii_alphanumeric()
                    || matches!(chars[i], '-' | '\'' | '`' | '.'))
            {
                word.push(chars[i]);
                i += 1;
            }
            out.push(ParsedSyllable {
                display: word.clone(),
                onset: String::new(),
                rime: word,
                is_independent: true,
                is_stacked_coda: false,
                starts_phrase: at_boundary,
                is_non_myanmar_token: true,
            });
            at_boundary = true;
            continue;
        }

        // Independent vowels / symbols
        if pending_onset_override.is_none() && is_independent_vowel_or_symbol(c) {
            let mut raw = String::new();
            raw.push(c);
            i += 1;
            while i < len && (is_tone_mark(chars[i]) || chars[i] == '\u{103A}') {
                raw.push(chars[i]);
                i += 1;
            }
            out.push(ParsedSyllable {
                display: raw.clone(),
                onset: String::new(),
                rime: raw,
                is_independent: true,
                is_stacked_coda: false,
                starts_phrase: at_boundary,
                is_non_myanmar_token: false,
            });
            at_boundary = false;
            continue;
        }

        let base_char = if let Some(ov) = pending_onset_override.take() {
            ov
        } else if is_consonant(c) {
            i += 1;
            c
        } else {
            // Skip ZWNJ/ZWJ/control scalars; preserve visible punctuation and emojis (e.g. "😃")
            i += 1;
            if !matches!(c, '\u{200B}' | '\u{200C}' | '\u{200D}' | '\u{FEFF}') && !c.is_control()
            {
                let mut sym = String::new();
                sym.push(c);
                while i < len
                    && (matches!(chars[i], '\u{FE0E}' | '\u{FE0F}' | '\u{200D}')
                        || matches!(chars[i] as u32, 0x1F3FB..=0x1F3FF))
                {
                    sym.push(chars[i]);
                    if chars[i] == '\u{200D}' && i + 1 < len {
                        i += 1;
                        sym.push(chars[i]);
                    }
                    i += 1;
                }
                let mapped = match sym.as_str() {
                    "\u{104A}" => ",".to_string(),
                    "\u{104B}" => ".".to_string(),
                    _ => sym.clone(),
                };
                out.push(ParsedSyllable {
                    display: sym,
                    onset: String::new(),
                    rime: mapped,
                    is_independent: true,
                    is_stacked_coda: false,
                    starts_phrase: at_boundary,
                    is_non_myanmar_token: true,
                });
                at_boundary = true;
            }
            continue;
        };

        let mut onset = String::new();
        onset.push(base_char);

        // Collect medials (ျ, ြ, ွ, ှ)
        while i < len && is_medial(chars[i]) {
            onset.push(chars[i]);
            i += 1;
        }

        // Collect vowel signs & anusvara (ါ, ာ, ိ, ီ, ု, ူ, ေ, ဲ, ံ)
        let mut rime = String::new();
        while i < len && is_vowel_sign(chars[i]) {
            rime.push(chars[i]);
            i += 1;
        }

        // Handle killed vowel like ော် / ါ် (ေ + ာ + ်)
        if (rime.ends_with('\u{102B}') || rime.ends_with('\u{102C}'))
            && i < len
            && chars[i] == '\u{103A}'
        {
            rime.push('\u{103A}');
            i += 1;
        }

        // Tone marks before or after asat (NFC puts \u{1037} before \u{103A})
        while i < len && is_tone_mark(chars[i]) {
            rime.push(chars[i]);
            i += 1;
        }

        // Check for explicit killed coda consonant: C_end + [\u{1037}] + \u{103A} (NOT followed by \u{1039})
        let mut is_stacked_coda = false;
        if i + 1 < len && is_consonant(chars[i]) {
            // Case 1: Kinzi `င + \u{103A} + \u{1039} + C_next`
            if chars[i] == '\u{1004}'
                && i + 2 < len
                && chars[i + 1] == '\u{103A}'
                && chars[i + 2] == '\u{1039}'
            {
                rime.push('\u{1004}');
                rime.push('\u{103A}');
                i += 3; // Next char at i is C_next
            }
            // Case 2: Double-sa `ဿ` (\u{103F}) acts as coda `သ်` + next onset `သ`
            else if chars[i] == '\u{103F}' {
                rime.push('သ');
                rime.push('\u{103A}');
                i += 1;
                pending_onset_override = Some('သ');
                is_stacked_coda = true;
            }
            // Case 3: Stacked consonant `C_coda + \u{1039} + C_next`
            else if chars[i + 1] == '\u{1039}' {
                rime.push(chars[i]);
                rime.push('\u{103A}');
                i += 2; // Next char at i is C_next
                is_stacked_coda = true;
            }
            // Case 4: Standard NFC killed coda `C_end + \u{1037} + \u{103A}`
            else if i + 2 < len
                && chars[i + 1] == '\u{1037}'
                && chars[i + 2] == '\u{103A}'
                && (i + 3 >= len || chars[i + 3] != '\u{1039}')
            {
                rime.push(chars[i]);
                rime.push('\u{1037}');
                rime.push('\u{103A}');
                i += 3;
                while i < len && is_tone_mark(chars[i]) {
                    rime.push(chars[i]);
                    i += 1;
                }
            }
            // Case 5: Standard killed coda `C_end + \u{103A}`
            else if chars[i + 1] == '\u{103A}'
                && (i + 2 >= len || chars[i + 2] != '\u{1039}')
            {
                rime.push(chars[i]);
                rime.push('\u{103A}');
                i += 2;
                while i < len && is_tone_mark(chars[i]) {
                    rime.push(chars[i]);
                    i += 1;
                }
            }
        }

        // Normalize tall aa \u{102B} -> round \u{102C} for rime matching, while preserving display
        let display = format!("{onset}{rime}");
        let norm_rime = rime.replace('\u{102B}', "\u{102C}");

        out.push(ParsedSyllable {
            display,
            onset,
            rime: norm_rime,
            is_independent: false,
            is_stacked_coda,
            starts_phrase: at_boundary,
            is_non_myanmar_token: false,
        });
        at_boundary = false;
    }

    out
}

fn onset_to_myanglish(onset: &str, sandhi: bool) -> (String, Vec<String>) {
    // Strip medial -w- (\u{103D}) and handle it separately unless onset is pure ဝ
    let has_w = onset != "ဝ" && onset != "ဝှ" && onset.contains('\u{103D}');
    let base_onset = if has_w {
        onset.replace('\u{103D}', "")
    } else {
        onset.to_string()
    };

    let (primary, mut alts): (&str, Vec<&str>) = match base_onset.as_str() {
        "က" => {
            if sandhi {
                ("g", vec!["k"])
            } else {
                ("k", vec!["g"])
            }
        }
        "ခ" => ("kh", vec!["hk", "k"]),
        "ဂ" => ("g", vec![]),
        "ဃ" => ("g", vec!["gh"]),
        "င" => ("ng", vec![]),
        "စ" => {
            if sandhi {
                ("z", vec!["s", "c"])
            } else {
                ("s", vec!["c", "z"])
            }
        }
        "ဆ" => ("s", vec!["hs", "ss", "c"]),
        "ဇ" => ("z", vec!["j"]),
        "ဈ" => ("z", vec![]),
        "ည" | "ဉ" => ("ny", vec![]),
        "ဋ" | "တ" => {
            if sandhi {
                ("d", vec!["t"])
            } else {
                ("t", vec!["d"])
            }
        }
        "ဌ" | "ထ" => ("ht", vec!["th", "t"]),
        "ဍ" | "ဎ" | "ဒ" => ("d", vec![]),
        "ဓ" => ("d", vec!["dh"]),
        "ဏ" | "န" => ("n", vec![]),
        "ပ" => {
            if sandhi {
                ("b", vec!["p"])
            } else {
                ("p", vec!["b"])
            }
        }
        "ဖ" => ("ph", vec!["hp", "f"]),
        "ဗ" => ("b", vec!["v"]),
        "ဘ" => ("b", vec!["bh", "p"]),
        "မ" => ("m", vec![]),
        "ယ" => ("y", vec![]),
        "ရ" => ("y", vec!["r"]),
        "လ" | "ဠ" => ("l", vec![]),
        "ဝ" => ("w", vec![]),
        "သ" => {
            if sandhi {
                ("th", vec!["d", "s"])
            } else {
                ("th", vec!["s"])
            }
        }
        "ဟ" => ("h", vec![]),
        "အ" => ("", vec![]),
        // Medials and pre-aspirated sonorants
        "ကျ" => {
            if sandhi {
                ("gy", vec!["ky", "j"])
            } else {
                ("ky", vec!["ch", "gy"])
            }
        }
        "ကြ" => {
            if sandhi {
                ("gy", vec!["ky", "kr"])
            } else {
                ("ky", vec!["kr", "gy"])
            }
        }
        "ချ" | "ခြ" => ("ch", vec!["khy", "khr"]),
        "ဂျ" | "ဂြ" => ("gy", vec!["j", "gr"]),
        "ငြ" => ("ngy", vec!["ny"]),
        "တြ" => ("tr", vec!["t"]),
        "ဒြ" => ("dr", vec!["d"]),
        "ပြ" => {
            if sandhi {
                ("by", vec!["py", "pr"])
            } else {
                ("py", vec!["pr", "by"])
            }
        }
        "ပျ" => ("py", vec!["by"]),
        "ဖြ" | "ဖျ" => ("phy", vec!["hpy", "phr", "fy"]),
        "ဗြ" | "ဗျ" => ("by", vec!["br"]),
        "မြ" => ("my", vec!["mr"]),
        "မျ" => ("my", vec![]),
        "လျ" => ("ly", vec![]),
        "ရှ" => ("sh", vec!["hy"]),
        "လျှ" => ("hly", vec!["lhy", "sh", "shy"]),
        "သျှ" => ("sh", vec!["shy"]),
        "နှ" => ("hn", vec!["nh"]),
        "မှ" => ("hm", vec!["mh"]),
        "လှ" => ("hl", vec!["lh"]),
        "ငှ" => ("hng", vec!["ngh"]),
        "ညှ" => ("hny", vec!["nyh"]),
        "ဝှ" => ("hw", vec!["wh"]),
        "မြှ" | "မျှ" => ("hmy", vec!["mhy"]),
        "ခွ" => ("khw", vec![]),
        _ => ("", vec![]),
    };

    if has_w {
        let p = format!("{primary}w");
        let a = alts.drain(..).map(|s| format!("{s}w")).collect();
        (p, a)
    } else {
        (primary.to_string(), alts.into_iter().map(str::to_string).collect())
    }
}

/// Map a normalized Myanmar rime (using round `\u{102C}`) to `(primary, variants)`.
fn rime_to_myanglish(rime: &str, onset_is_empty: bool, has_w_in_onset: bool) -> (&'static str, &'static [&'static str]) {
    // Special rime when medial -w- was already extracted from onset for ွန် / ွတ် / ွပ်
    if has_w_in_onset {
        match rime {
            "န်" | "န်း" | "န့်" => return ("un", &["oon", "wan"]),
            "တ်" | "ပ်" => return ("ut", &["oot", "wat"]),
            _ => {}
        }
    }

    match rime {
        // Open inherent vowel `a`
        "" => ("a", &[]),
        "\u{102C}" => {
            if onset_is_empty {
                ("ar", &["a"])
            } else {
                ("ar", &["a", "ah"])
            }
        }
        "\u{102C}\u{1038}" => ("ar", &["arr", "a", "ah"]),
        "\u{102C}\u{1037}" => ("a", &["ar"]),

        // -i / -ee
        "\u{102D}" => ("i", &["e"]),
        "\u{102D}\u{1037}" => ("i", &[]),
        "\u{102E}" => ("yi", &["ee", "i", "ii"]),
        "\u{102E}\u{1038}" => ("ee", &["i", "ii", "ey"]),

        // -u / -oo / -uu
        "\u{102F}" => ("u", &["oo"]),
        "\u{102F}\u{1037}" => ("u", &[]),
        "\u{1030}" => ("u", &["oo", "uu"]),
        "\u{1030}\u{1038}" => ("uu", &["u", "oo"]),

        // -e / -ay
        "\u{1031}" | "\u{1031}\u{1038}" | "\u{1031}\u{1037}" => ("ay", &["aye", "ei", "e"]),

        // -ae / -eh
        "\u{1032}" | "\u{1032}\u{1037}" => ("ae", &["eh", "air", "ael"]),

        // -aw
        "\u{1031}\u{102C}\u{103A}" | "\u{1031}\u{102C}" => ("aw", &["au", "or", "aww"]),
        "\u{1031}\u{102C}\u{1037}" => ("awt", &["ot", "aw"]),

        // -o / -oe
        "\u{102D}\u{102F}" => ("o", &["oh", "ou", "oe"]),
        "\u{102D}\u{102F}\u{1037}" => ("o", &["oe", "ou"]),
        "\u{102D}\u{102F}\u{1038}" => ("oe", &["o", "oh", "oo"]),
        "\u{102D}\u{102F}ယ်" => ("o", &["oh", "oe"]),
        "\u{102D}\u{102F}လ်" => ("o", &["ol"]),

        // Nasalized & diphthong rimes
        "\u{1031}\u{102C}င်" | "\u{1031}\u{102C}င်း" => ("aung", &["oung", "aun"]),
        "\u{1031}\u{102C}င့်" => ("aung", &["aunt", "ount"]),
        "\u{102D}\u{102F}င်" | "\u{102D}\u{102F}င်း" | "\u{102D}\u{102F}င့်" => {
            ("aing", &["ine", "aine", "eing"])
        }
        "\u{102D}န်" | "\u{102D}န်း" | "\u{102D}န့်" => ("ein", &["ain", "ane"]),
        "\u{102D}မ်" | "\u{102D}မ့်" | "\u{102D}မ်း" => ("ein", &["ain", "eim", "ame"]),
        "\u{102F}န်" | "\u{102F}န်း" | "\u{102F}န့်" => ("one", &["on", "own", "oan"]),
        "\u{102F}မ်" | "\u{102F}မ်း" => ("one", &["ohm", "oom", "on"]),
        "\u{102F}\u{1036}" | "\u{102F}\u{1036}\u{1038}" | "\u{102F}\u{1036}\u{1037}" => {
            ("one", &["on", "own", "ohm", "ohn"])
        }

        // Checked stop rimes
        "\u{1031}\u{102C}က်" => ("auk", &["ouk", "out", "aut"]),
        "\u{102D}\u{102F}က်" => ("aik", &["ite", "ike", "aite"]),
        "\u{102F}တ်" | "\u{102F}ပ်" => ("ote", &["oat", "oke", "ut"]),
        "\u{102D}တ်" | "\u{102D}ပ်" => ("eit", &["ate", "ait", "eik", "ake"]),

        // Basic finals
        "က်" => ("et", &["ek", "at"]),
        "င်" | "င်း" | "င့်" => ("in", &["ing", "inn"]),
        "ဉ်" | "ဉ်း" => ("in", &["zin", "sin"]),
        "စ်" => ("it", &["et"]),
        "ည်" => ("yi", &["i", "e", "ey"]),
        "ည်း" => ("ae", &["ee", "ye", "e"]),
        "တ်" => ("at", &[]),
        "ပ်" => ("ap", &["at"]),
        "န်" | "န်း" | "န့်" => ("an", &["arn"]),
        "မ်" | "မ်း" | "မ့်" => ("an", &["am", "arn"]),
        "\u{1036}" | "\u{1036}\u{1038}" | "\u{1036}\u{1037}" => ("an", &["am", "arn"]),
        "ယ်" | "ယ်\u{1038}" => ("al", &["el", "ae", "ell"]),
        "လ်" => ("al", &["l"]),
        "ဝ်" => ("aw", &["w"]),
        "သ်" => ("at", &["ath"]),
        "ဟ်" => ("ah", &[]),
        _ => ("a", &[]),
    }
}

fn independent_to_myanglish(token: &str) -> (String, Vec<String>) {
    match token {
        "ဦး" => ("oo".to_string(), vec!["u".into(), "ohn".into()]),
        "ဦ" => ("oo".to_string(), vec!["u".into()]),
        "ဥ" => ("u".to_string(), vec!["oo".into()]),
        "ဤ" => ("i".to_string(), vec!["ee".into(), "ei".into()]),
        "ဣ" => ("i".to_string(), vec!["ei".into()]),
        "၏" => ("ei".to_string(), vec!["i".into(), "yi".into()]),
        "ဧ" => ("aye".to_string(), vec!["ae".into(), "ay".into()]),
        "ဩ" => ("aw".to_string(), vec!["aww".into(), "au".into()]),
        "ဪ" => ("aw".to_string(), vec!["aww".into()]),
        "၍" => ("ywe".to_string(), vec!["yway".into()]),
        "၌" => ("hnaik".to_string(), vec!["nhaik".into()]),
        "၎" => ("lagaung".to_string(), vec!["la gaung".into()]),
        _ if token
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '\'') =>
        {
            (token.to_string(), Vec::new())
        }
        _ => (token.to_string(), Vec::new()),
    }
}

/// Convert a single parsed syllable into natural Myanglish + variants, factoring in
/// spoken particle preferences and post-vocalic/nasal voicing sandhi.
fn romanize_parsed_syllable(sym: &ParsedSyllable, sandhi: bool) -> ReverseSyllable {
    if sym.is_independent {
        let (primary, variants) = independent_to_myanglish(&sym.rime);
        return ReverseSyllable {
            myanmar_display: sym.display.clone(),
            primary,
            variants,
            triggers_sandhi: !sym.is_non_myanmar_token,
        };
    }

    // High-frequency everyday syllable overrides for natural spoken Myanglish
    let override_match: Option<(&str, &[&str])> = match sym.display.as_str() {
        "နေ" => Some(("nay", &["nae"])),
        "ပေး" => Some((if sandhi { "bay" } else { "pay" }, &["pay", "bay", "paye"])),
        "ပီ" => Some(("pyi", &["pi", "byi"])),
        "ကောင်း" => Some((if sandhi { "kaung" } else { "kaung" }, &["gaung", "kg"])),
        "လား" => Some(("lar", &["la", "lah"])),
        "လဲ" => Some(("lae", &["le", "leh"])),
        "လည်း" => Some(("lae", &["le", "lel"])),
        "တယ်" => Some((if sandhi { "tal" } else { "tal" }, &["de", "te", "dal", "tl"])),
        "မယ်" => Some(("mal", &["mel", "mae", "ml"])),
        "ဘူး" => Some(("buu", &["bu", "boo"])),
        "ပြီး" => Some(("pyi", &["pyee", "pi"])),
        "ပြီ" => Some((if sandhi { "bi" } else { "pyi" }, &["pyi", "byi", "pi"])),
        "ပါ" => Some((if sandhi { "ba" } else { "par" }, &["pa", "par", "ba", "pr"])),
        "မှာ" => Some(("mhar", &["hma", "ma"])),
        "နဲ့" => Some(("nae", &["naet", "nat", "neh"])),
        "ရဲ့" => Some(("yae", &["ye", "yeh"])),
        "တွေ" => Some((if sandhi { "dway" } else { "tway" }, &["tway", "dway", "twy"])),
        "တို့" => Some((if sandhi { "do" } else { "toe" }, &["do", "doh", "toe"])),
        "ကို" => Some((if sandhi { "ko" } else { "ko" }, &["go"])),
        "ကိုယ်" => Some(("ko", &["go"])),
        "ဘယ်" => Some(("bal", &["bae", "bel"])),
        "သူ" => Some((if sandhi { "du" } else { "thu" }, &["thu", "su"])),
        "ဟုတ်" => Some(("hote", &["hoat", "ht"])),
        "ကဲ့" => Some(("kae", &["ke", "keh"])),
        "ကြီး" => Some((if sandhi { "gyi" } else { "kyee" }, &["gyi", "kyi", "kyee"])),
        "ကြိုက်" => Some(("kyite", &["kyaite", "gyaik"])),
        "လုပ်" => Some(("lote", &["loat", "lut"])),
        "သောက်" => Some(("thauk", &["thout"])),
        "နောက်" => Some(("nauk", &["nout"])),
        "ရှိ" => Some(("shi", &["she"])),
        "သိ" => Some(("thi", &["si"])),
        "ရေ" => Some(("yay", &["ye", "ray"])),
        "ရွှေ" => Some(("shwe", &[])),
        "ကျေး" => Some(("kyay", &["kye"])),
        "ဇူး" => Some(("zu", &["zuu", "zoo"])),
        "ဖုန်း" => Some(("phone", &["hpone", "ph"])),
        "အိမ်" => Some(("ain", &["ein", "eain"])),
        "အိပ်" => Some(("ate", &["eik", "ait"])),
        "တော့" => Some(("tawt", &["tot", "daw"])),
        "ပေါ့" => Some(("pawt", &["paw", "pot"])),
        "နော်" => Some(("naw", &["nawt", "nor"])),
        "ရ" => Some(("ya", &["ra"])),
        "သွား" => Some(("thwar", &["thwa", "thw"])),
        "စား" => Some(("sar", &["sarr", "sa"])),
        "ပြော" => Some(("pyaw", &["pyor"])),
        "မြန်" => Some(("myan", &[])),
        "မာ" => Some(("mar", &["ma"])),
        "မင်" => Some(("min", &[])),
        "ဂ" => Some(("ga", &[])),
        "လာ" => Some(("lar", &["la"])),
        _ => None,
    };

    let is_stop_final = sym.display.ends_with("က်")
        || sym.display.ends_with("စ်")
        || sym.display.ends_with("တ်")
        || sym.display.ends_with("ပ်");

    if let Some((prim, vars)) = override_match {
        return ReverseSyllable {
            myanmar_display: sym.display.clone(),
            primary: prim.to_string(),
            variants: vars.iter().map(|s| (*s).to_string()).collect(),
            triggers_sandhi: !is_stop_final,
        };
    }

    let has_w_in_onset = sym.onset != "ဝ" && sym.onset != "ဝှ" && sym.onset.contains('\u{103D}');
    // Check if rime handles medial -w- (`ွန်`, `ွတ်`, `ွပ်`)
    let rime_absorbs_w = has_w_in_onset
        && matches!(
            sym.rime.as_str(),
            "န်" | "န်း" | "န့်" | "တ်" | "ပ်"
        );

    let onset_for_rule = if rime_absorbs_w {
        sym.onset.replace('\u{103D}', "")
    } else {
        sym.onset.clone()
    };

    let (onset_p, onset_alts) = onset_to_myanglish(&onset_for_rule, sandhi);
    let (rime_p, rime_alts) = if sym.is_stacked_coda && sym.rime == "မ်" {
        ("am", &["an", "a"][..])
    } else {
        rime_to_myanglish(&sym.rime, onset_p.is_empty(), rime_absorbs_w)
    };

    let primary = format!("{onset_p}{rime_p}");
    let mut seen = HashSet::new();
    seen.insert(primary.clone());
    let mut variants = Vec::new();

    for r_alt in rime_alts {
        let v = format!("{onset_p}{r_alt}");
        if seen.insert(v.clone()) {
            variants.push(v);
        }
    }
    for o_alt in &onset_alts {
        let v = format!("{o_alt}{rime_p}");
        if seen.insert(v.clone()) {
            variants.push(v);
        }
    }

    ReverseSyllable {
        myanmar_display: sym.display.clone(),
        primary,
        variants,
        triggers_sandhi: !is_stop_final,
    }
}

/// Romanize any Myanmar word or phrase into natural spoken Myanglish, joined Myanglish,
/// alternate variants, and per-syllable breakdown.
pub fn romanize_myanmar(input: &str) -> ReverseRomanization {
    let parsed = parse_myanmar_syllables(input);
    let mut syllables = Vec::with_capacity(parsed.len());
    let mut prev_sandhi = false;

    for sym in &parsed {
        if sym.starts_phrase {
            prev_sandhi = false;
        }
        let rev = romanize_parsed_syllable(sym, prev_sandhi);
        prev_sandhi = rev.triggers_sandhi;
        syllables.push(rev);
    }

    let primary_parts: Vec<&str> = syllables
        .iter()
        .map(|s| s.primary.as_str())
        .filter(|s| !s.is_empty())
        .collect();
    let primary_spaced = primary_parts.join(" ");
    let primary_joined = primary_parts.concat();

    let mut seen = HashSet::new();
    if !primary_spaced.is_empty() {
        seen.insert(primary_spaced.clone());
    }
    let mut variants = Vec::new();

    if syllables.len() > 1 && !primary_joined.is_empty() && seen.insert(primary_joined.clone()) {
        variants.push(primary_joined.clone());
    }

    // Generate top single-syllable or compound alternative spellings (up to 6)
    if syllables.len() == 1 {
        for v in &syllables[0].variants {
            if seen.insert(v.clone()) {
                variants.push(v.clone());
            }
        }
    } else if !syllables.is_empty() {
        // Vary each syllable individually from primary to produce natural alternatives
        for idx in 0..syllables.len() {
            for alt in syllables[idx].variants.iter().take(2) {
                let mut parts: Vec<&str> = primary_parts.clone();
                if idx < parts.len() {
                    parts[idx] = alt.as_str();
                    let spaced = parts.join(" ");
                    if seen.insert(spaced.clone()) {
                        variants.push(spaced);
                    }
                    if variants.len() >= 6 {
                        break;
                    }
                }
            }
            if variants.len() >= 6 {
                break;
            }
        }
    }

    ReverseRomanization {
        primary_spaced,
        primary_joined,
        variants,
        syllables,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn romanizes_common_phrases_naturally() {
        let nkl = romanize_myanmar("နေကောင်းလား");
        assert_eq!(nkl.primary_spaced, "nay kaung lar");
        assert_eq!(nkl.syllables.len(), 3);
        assert_eq!(nkl.syllables[0].myanmar_display, "နေ");
        assert_eq!(nkl.syllables[1].myanmar_display, "ကောင်း");
        assert_eq!(nkl.syllables[2].myanmar_display, "လား");

        let mglp = romanize_myanmar("မင်္ဂလာပါ");
        assert_eq!(mglp.primary_joined, "mingalarba");
        assert_eq!(mglp.syllables[0].myanmar_display, "မင်");
        assert_eq!(mglp.syllables[1].myanmar_display, "ဂ");
        assert_eq!(mglp.syllables[2].myanmar_display, "လာ");
        assert_eq!(mglp.syllables[3].myanmar_display, "ပါ");
    }

    #[test]
    fn romanizes_stacked_conjuncts_and_medial_order() {
        let shwe = romanize_myanmar("ရွှေ");
        assert_eq!(shwe.primary_spaced, "shwe");

        let mdy = romanize_myanmar("မန္တလေး");
        assert_eq!(mdy.primary_spaced, "man da lay");

        let kaba = romanize_myanmar("ကမ္ဘာ");
        assert_eq!(kaba.primary_spaced, "kam bar");

        let ptn = romanize_myanmar("ပြဿနာ");
        assert_eq!(ptn.primary_spaced, "pyat tha nar");
    }
}
