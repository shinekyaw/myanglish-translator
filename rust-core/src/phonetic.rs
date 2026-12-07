use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct PhoneticCandidate {
    pub myanmar: String,
    pub phonetic_score: i32,
}

struct OnsetRule {
    roman: &'static str,
    /// `(myanmar_onset, base_score, is_voiced_sandhi)`
    targets: &'static [(&'static str, i32, bool)],
}

struct RimeRule {
    roman: &'static str,
    /// `(rime_template, score, uses_a_vowel_aa)`
    targets: &'static [(&'static str, i32, bool)],
}

const ONSET_RULES: &[OnsetRule] = &[
    // Pre-aspirated sonorants (both hC and Ch orderings) & 3-char clusters
    OnsetRule { roman: "hny", targets: &[("ညှ", 100, false)] },
    OnsetRule { roman: "nyh", targets: &[("ညှ", 100, false)] },
    OnsetRule { roman: "nhy", targets: &[("ညှ", 96, false)] },
    OnsetRule { roman: "hng", targets: &[("ငှ", 100, false)] },
    OnsetRule { roman: "ngh", targets: &[("ငှ", 100, false)] },
    OnsetRule { roman: "nhg", targets: &[("ငှ", 94, false)] },
    OnsetRule { roman: "hpy", targets: &[("ဖြ", 100, false), ("ဖျ", 88, false)] },
    OnsetRule { roman: "phy", targets: &[("ဖြ", 100, false), ("ဖျ", 88, false)] },
    OnsetRule { roman: "phr", targets: &[("ဖြ", 100, false), ("ဖျ", 76, false)] },
    OnsetRule { roman: "hmy", targets: &[("မြှ", 98, false), ("မျှ", 96, false)] },
    OnsetRule { roman: "mhy", targets: &[("မြှ", 98, false), ("မျှ", 96, false)] },
    OnsetRule { roman: "hly", targets: &[("လျှ", 100, false), ("လျ", 72, false)] },
    OnsetRule { roman: "lhy", targets: &[("လျှ", 100, false), ("လျ", 72, false)] },
    OnsetRule { roman: "khy", targets: &[("ချ", 100, false), ("ခြ", 94, false)] },
    OnsetRule { roman: "chy", targets: &[("ချ", 100, false), ("ခြ", 92, false)] },
    OnsetRule { roman: "khr", targets: &[("ခြ", 100, false), ("ချ", 75, false)] },
    OnsetRule { roman: "ngy", targets: &[("ငြ", 96, false), ("င", 55, false)] },
    OnsetRule { roman: "shy", targets: &[("လျှ", 96, false), ("ရှ", 88, false)] },
    // 2-char clusters & medials
    OnsetRule { roman: "ky", targets: &[("ကျ", 100, false), ("ကြ", 96, false), ("ချ", 42, false), ("ခြ", 38, false)] },
    OnsetRule { roman: "ch", targets: &[("ချ", 100, false), ("ခြ", 92, false), ("ကျ", 48, false), ("ကြ", 42, false)] },
    OnsetRule { roman: "gy", targets: &[("ဂျ", 95, false), ("ကြ", 90, true), ("ကျ", 84, true), ("ချ", 56, true), ("ခြ", 52, true)] },
    OnsetRule { roman: "py", targets: &[("ပြ", 100, false), ("ပျ", 92, false)] },
    OnsetRule { roman: "by", targets: &[("ဗျ", 95, false), ("ပြ", 86, true), ("မြ", 60, false), ("ဗြ", 58, false)] },
    OnsetRule { roman: "my", targets: &[("မြ", 100, false), ("မျ", 92, false)] },
    OnsetRule { roman: "ly", targets: &[("လျ", 100, false), ("လျှ", 76, false)] },
    OnsetRule { roman: "fy", targets: &[("ဖျ", 95, false), ("ဖြ", 90, false)] },
    OnsetRule { roman: "sh", targets: &[("ရှ", 100, false), ("လျှ", 76, false), ("ဆ", 40, false)] },
    OnsetRule { roman: "hy", targets: &[("ရှ", 96, false), ("လျှ", 78, false)] },
    OnsetRule { roman: "th", targets: &[("သ", 100, false), ("ထ", 38, false)] },
    OnsetRule { roman: "dh", targets: &[("ဓ", 92, false), ("ဒ", 86, false)] },
    OnsetRule { roman: "kh", targets: &[("ခ", 100, false), ("က", 48, false)] },
    OnsetRule { roman: "hk", targets: &[("ခ", 100, false)] },
    OnsetRule { roman: "hs", targets: &[("ဆ", 100, false), ("စ", 45, false)] },
    OnsetRule { roman: "ss", targets: &[("ဆ", 100, false), ("စ", 50, false)] },
    OnsetRule { roman: "ht", targets: &[("ထ", 100, false), ("တ", 45, false)] },
    OnsetRule { roman: "ph", targets: &[("ဖ", 100, false), ("ပ", 42, false)] },
    OnsetRule { roman: "hp", targets: &[("ဖ", 100, false)] },
    OnsetRule { roman: "bh", targets: &[("ဘ", 96, false), ("ဗ", 72, false)] },
    OnsetRule { roman: "hn", targets: &[("နှ", 100, false), ("န", 40, false)] },
    OnsetRule { roman: "nh", targets: &[("နှ", 100, false), ("န", 40, false)] },
    OnsetRule { roman: "hm", targets: &[("မှ", 100, false), ("မ", 40, false)] },
    OnsetRule { roman: "mh", targets: &[("မှ", 100, false), ("မ", 40, false)] },
    OnsetRule { roman: "hl", targets: &[("လှ", 100, false), ("လ", 40, false)] },
    OnsetRule { roman: "lh", targets: &[("လှ", 100, false), ("လ", 40, false)] },
    OnsetRule { roman: "hw", targets: &[("ဝှ", 100, false)] },
    OnsetRule { roman: "wh", targets: &[("ဝှ", 100, false)] },
    OnsetRule { roman: "ng", targets: &[("င", 100, false)] },
    OnsetRule { roman: "ny", targets: &[("ည", 100, false), ("ငြ", 76, false), ("ဉ", 45, false)] },
    OnsetRule { roman: "tr", targets: &[("တြ", 86, false), ("ထြ", 72, false)] },
    OnsetRule { roman: "kr", targets: &[("ကြ", 96, false), ("ခြ", 68, false)] },
    OnsetRule { roman: "gr", targets: &[("ကြ", 92, true), ("ဂြ", 88, false)] },
    OnsetRule { roman: "dr", targets: &[("ဒြ", 92, false), ("တြ", 65, true)] },
    OnsetRule { roman: "pr", targets: &[("ပြ", 96, false), ("ဖြ", 58, false)] },
    OnsetRule { roman: "br", targets: &[("ဗြ", 90, false), ("ပြ", 84, true), ("မြ", 55, false)] },
    OnsetRule { roman: "mr", targets: &[("မြ", 96, false)] },
    // Single-char onsets
    OnsetRule { roman: "k", targets: &[("က", 100, false), ("ခ", 48, false), ("ဂ", 32, false)] },
    OnsetRule { roman: "g", targets: &[("ဂ", 90, false), ("က", 78, true), ("ခ", 46, true)] },
    OnsetRule { roman: "s", targets: &[("စ", 95, false), ("ဆ", 92, false), ("သ", 44, false)] },
    OnsetRule { roman: "c", targets: &[("စ", 92, false), ("ဆ", 88, false), ("က", 40, false)] },
    OnsetRule { roman: "z", targets: &[("ဇ", 100, false), ("ဈ", 82, false), ("စ", 58, true), ("ဆ", 52, true)] },
    OnsetRule { roman: "j", targets: &[("ဂျ", 92, false), ("ဇ", 72, false), ("ကျ", 70, true), ("ကြ", 64, true), ("ချ", 58, true), ("ခြ", 54, true)] },
    OnsetRule { roman: "t", targets: &[("တ", 100, false), ("ထ", 56, false), ("ဒ", 40, false)] },
    OnsetRule { roman: "d", targets: &[("ဒ", 96, false), ("တ", 78, true), ("ထ", 54, true), ("သ", 52, true), ("ဓ", 48, false)] },
    OnsetRule { roman: "n", targets: &[("န", 100, false), ("နှ", 48, false), ("ဏ", 30, false)] },
    OnsetRule { roman: "p", targets: &[("ပ", 100, false), ("ဖ", 46, false), ("ဘ", 38, false)] },
    OnsetRule { roman: "f", targets: &[("ဖ", 100, false)] },
    OnsetRule { roman: "b", targets: &[("ဘ", 98, false), ("ဗ", 86, false), ("ပ", 68, true), ("ဖ", 44, true)] },
    OnsetRule { roman: "v", targets: &[("ဗ", 96, false), ("ဘ", 86, false)] },
    OnsetRule { roman: "m", targets: &[("မ", 100, false), ("မှ", 52, false)] },
    OnsetRule { roman: "y", targets: &[("ရ", 96, false), ("ယ", 94, false)] },
    OnsetRule { roman: "r", targets: &[("ရ", 100, false), ("ယ", 55, false)] },
    OnsetRule { roman: "l", targets: &[("လ", 100, false), ("လှ", 44, false), ("ဠ", 25, false)] },
    OnsetRule { roman: "w", targets: &[("ဝ", 100, false)] },
    OnsetRule { roman: "h", targets: &[("ဟ", 100, false), ("ထ", 30, false)] },
    OnsetRule { roman: "", targets: &[("အ", 100, false)] },
];

const RIME_RULES: &[RimeRule] = &[
    // 4-5 char rimes
    RimeRule {
        roman: "aung",
        targets: &[
            ("\u{1031}{AA}င်\u{1038}", 100, true),
            ("\u{1031}{AA}င်", 96, true),
            ("\u{1031}{AA}င့်", 88, true),
        ],
    },
    RimeRule {
        roman: "oung",
        targets: &[
            ("\u{1031}{AA}င်\u{1038}", 95, true),
            ("\u{1031}{AA}င်", 92, true),
            ("\u{1031}{AA}င့်", 84, true),
        ],
    },
    RimeRule {
        roman: "aunt",
        targets: &[
            ("\u{1031}{AA}င့်", 100, true),
            ("\u{1031}{AA}င်", 82, true),
        ],
    },
    RimeRule {
        roman: "ount",
        targets: &[
            ("\u{1031}{AA}င့်", 96, true),
            ("\u{1031}{AA}င်", 80, true),
        ],
    },
    RimeRule {
        roman: "aing",
        targets: &[
            ("\u{102D}\u{102F}င်", 100, false),
            ("\u{102D}\u{102F}င်\u{1038}", 96, false),
            ("\u{102D}\u{102F}င့်", 86, false),
        ],
    },
    RimeRule {
        roman: "aine",
        targets: &[
            ("\u{102D}\u{102F}င်", 98, false),
            ("\u{102D}\u{102F}င်\u{1038}", 94, false),
            ("\u{102D}\u{102F}င့်", 84, false),
        ],
    },
    RimeRule {
        roman: "eing",
        targets: &[
            ("\u{102D}\u{102F}င်", 92, false),
            ("\u{102D}\u{102F}င်\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "eain",
        targets: &[
            ("\u{102D}မ်", 100, false),
            ("\u{102D}န်", 94, false),
            ("\u{102D}န်\u{1038}", 86, false),
        ],
    },
    RimeRule {
        roman: "aite",
        targets: &[
            ("\u{102D}\u{102F}က်", 98, false),
            ("\u{102D}တ်", 82, false),
            ("\u{102D}ပ်", 80, false),
        ],
    },
    // 3-char rimes
    RimeRule {
        roman: "aun",
        targets: &[
            ("\u{1031}{AA}င်", 92, true),
            ("\u{1031}{AA}င်\u{1038}", 90, true),
        ],
    },
    RimeRule {
        roman: "oun",
        targets: &[
            ("\u{1031}{AA}င်", 88, true),
            ("\u{1031}{AA}င်\u{1038}", 86, true),
        ],
    },
    RimeRule {
        roman: "ine",
        targets: &[
            ("\u{102D}\u{102F}င်", 100, false),
            ("\u{102D}\u{102F}င်\u{1038}", 96, false),
            ("\u{102D}\u{102F}င့်", 86, false),
        ],
    },
    RimeRule {
        roman: "auk",
        targets: &[("\u{1031}{AA}က်", 100, true)],
    },
    RimeRule {
        roman: "ouk",
        targets: &[("\u{1031}{AA}က်", 94, true)],
    },
    RimeRule {
        roman: "out",
        targets: &[("\u{1031}{AA}က်", 100, true)],
    },
    RimeRule {
        roman: "aut",
        targets: &[("\u{1031}{AA}က်", 94, true)],
    },
    RimeRule {
        roman: "aik",
        targets: &[("\u{102D}\u{102F}က်", 100, false)],
    },
    RimeRule {
        roman: "ite",
        targets: &[("\u{102D}\u{102F}က်", 96, false)],
    },
    RimeRule {
        roman: "ike",
        targets: &[("\u{102D}\u{102F}က်", 95, false)],
    },
    RimeRule {
        roman: "ein",
        targets: &[
            ("\u{102D}န်", 100, false),
            ("\u{102D}န်\u{1038}", 92, false),
            ("\u{102D}မ်", 90, false),
            ("\u{102D}မ့်", 80, false),
        ],
    },
    RimeRule {
        roman: "ain",
        targets: &[
            ("\u{102D}မ်", 96, false),
            ("\u{102D}န်", 92, false),
            ("\u{102D}န်\u{1038}", 86, false),
            ("\u{102D}\u{102F}င်", 80, false),
        ],
    },
    RimeRule {
        roman: "ane",
        targets: &[
            ("\u{102D}န်", 98, false),
            ("\u{102D}န်\u{1038}", 94, false),
            ("\u{102D}မ်", 88, false),
        ],
    },
    RimeRule {
        roman: "ame",
        targets: &[
            ("\u{102D}မ်", 96, false),
            ("\u{102D}မ့်", 86, false),
            ("\u{102D}န်", 82, false),
        ],
    },
    RimeRule {
        roman: "aim",
        targets: &[
            ("\u{102D}မ်", 96, false),
            ("\u{102D}မ့်", 86, false),
        ],
    },
    RimeRule {
        roman: "eim",
        targets: &[
            ("\u{102D}မ်", 98, false),
            ("\u{102D}မ့်", 88, false),
        ],
    },
    RimeRule {
        roman: "eit",
        targets: &[("\u{102D}တ်", 100, false), ("\u{102D}ပ်", 94, false)],
    },
    RimeRule {
        roman: "ait",
        targets: &[("\u{102D}ပ်", 94, false), ("\u{102D}တ်", 90, false)],
    },
    RimeRule {
        roman: "ate",
        targets: &[("\u{102D}ပ်", 96, false), ("\u{102D}တ်", 94, false)],
    },
    RimeRule {
        roman: "eik",
        targets: &[("\u{102D}ပ်", 94, false), ("\u{102D}တ်", 90, false)],
    },
    RimeRule {
        roman: "ake",
        targets: &[("\u{102D}တ်", 94, false), ("\u{102D}ပ်", 94, false)],
    },
    RimeRule {
        roman: "ade",
        targets: &[("\u{102D}တ်", 92, false), ("\u{102D}ပ်", 88, false)],
    },
    RimeRule {
        roman: "ape",
        targets: &[("\u{102D}ပ်", 96, false), ("\u{102D}တ်", 86, false)],
    },
    RimeRule {
        roman: "ote",
        targets: &[("\u{102F}ပ်", 98, false), ("\u{102F}တ်", 98, false)],
    },
    RimeRule {
        roman: "oke",
        targets: &[("\u{102F}ပ်", 94, false), ("\u{102F}တ်", 94, false)],
    },
    RimeRule {
        roman: "oat",
        targets: &[("\u{102F}ပ်", 98, false), ("\u{102F}တ်", 98, false)],
    },
    RimeRule {
        roman: "oak",
        targets: &[
            ("\u{102F}ပ်", 94, false),
            ("\u{102F}တ်", 94, false),
            ("\u{1031}{AA}က်", 76, true),
        ],
    },
    RimeRule {
        roman: "one",
        targets: &[
            ("\u{102F}န်\u{1038}", 98, false),
            ("\u{102F}န်", 95, false),
            ("\u{102F}\u{1036}", 95, false),
            ("\u{102F}\u{1036}\u{1038}", 92, false),
        ],
    },
    RimeRule {
        roman: "ohn",
        targets: &[
            ("\u{102F}\u{1036}", 92, false),
            ("\u{102F}\u{1036}\u{1038}", 92, false),
            ("\u{102F}န်", 88, false),
        ],
    },
    RimeRule {
        roman: "own",
        targets: &[
            ("\u{102F}\u{1036}", 94, false),
            ("\u{102F}န်", 92, false),
            ("\u{102F}န်\u{1038}", 90, false),
            ("\u{102F}\u{1036}\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "ohm",
        targets: &[
            ("\u{102F}\u{1036}", 94, false),
            ("\u{102F}\u{1036}\u{1038}", 92, false),
            ("\u{102F}မ်", 86, false),
        ],
    },
    RimeRule {
        roman: "oan",
        targets: &[
            ("\u{102F}န်", 92, false),
            ("\u{102F}\u{1036}", 92, false),
            ("\u{102F}\u{1036}\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "oom",
        targets: &[
            ("\u{102F}\u{1036}", 94, false),
            ("\u{102F}\u{1036}\u{1038}", 90, false),
        ],
    },
    RimeRule {
        roman: "oon",
        targets: &[
            ("\u{103D}န်\u{1038}", 94, false),
            ("\u{103D}န်", 92, false),
            ("\u{102F}န်", 90, false),
            ("\u{102F}န်\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "oot",
        targets: &[
            ("\u{103D}တ်", 94, false),
            ("\u{102F}တ်", 92, false),
            ("\u{102F}ပ်", 88, false),
        ],
    },
    RimeRule {
        roman: "arr",
        targets: &[("{AA}\u{1038}", 98, true), ("{AA}", 94, true)],
    },
    RimeRule {
        roman: "arn",
        targets: &[("န်", 92, false), ("န်\u{1038}", 88, false), ("\u{1036}", 86, false)],
    },
    RimeRule {
        roman: "awt",
        targets: &[("\u{1031}{AA}\u{1037}", 98, true)],
    },
    RimeRule {
        roman: "aww",
        targets: &[("\u{1031}{AA}\u{103A}", 98, true), ("\u{1031}{AA}", 94, true)],
    },
    RimeRule {
        roman: "aye",
        targets: &[
            ("\u{1031}", 98, false),
            ("\u{1031}\u{1038}", 98, false),
            ("\u{1031}\u{1037}", 88, false),
        ],
    },
    RimeRule {
        roman: "ell",
        targets: &[("ယ်", 96, false), ("\u{1032}", 88, false), ("ည်", 80, false)],
    },
    RimeRule {
        roman: "air",
        targets: &[("\u{1032}", 96, false), ("\u{1032}\u{1037}", 92, false), ("ယ်", 84, false)],
    },
    RimeRule {
        roman: "ael",
        targets: &[("\u{1032}", 96, false), ("ယ်", 90, false)],
    },
    // 2-char rimes
    RimeRule {
        roman: "aw",
        targets: &[
            ("\u{1031}{AA}\u{103A}", 100, true),
            ("\u{1031}{AA}", 96, true),
            ("\u{1031}{AA}\u{1037}", 92, true),
        ],
    },
    RimeRule {
        roman: "au",
        targets: &[("\u{1031}{AA}\u{103A}", 92, true), ("\u{1031}{AA}", 88, true)],
    },
    RimeRule {
        roman: "or",
        targets: &[("\u{1031}{AA}\u{103A}", 88, true), ("\u{1031}{AA}", 84, true)],
    },
    RimeRule {
        roman: "ot",
        targets: &[("\u{1031}{AA}\u{1037}", 94, true), ("\u{1031}{AA}\u{103A}", 84, true)],
    },
    RimeRule {
        roman: "ay",
        targets: &[
            ("\u{1031}", 100, false),
            ("\u{1031}\u{1038}", 98, false),
            ("\u{1031}\u{1037}", 90, false),
        ],
    },
    RimeRule {
        roman: "ei",
        targets: &[
            ("\u{1031}", 94, false),
            ("\u{1031}\u{1038}", 92, false),
            ("\u{102D}", 80, false),
            ("\u{102E}", 78, false),
        ],
    },
    RimeRule {
        roman: "ey",
        targets: &[
            ("\u{1031}", 92, false),
            ("\u{1031}\u{1038}", 90, false),
            ("\u{102E}\u{1038}", 84, false),
            ("ည်", 80, false),
        ],
    },
    RimeRule {
        roman: "ae",
        targets: &[
            ("\u{1032}", 100, false),
            ("\u{1032}\u{1037}", 94, false),
            ("ည်\u{1038}", 90, false),
            ("ည့်", 88, false),
            ("ယ်", 86, false),
        ],
    },
    RimeRule {
        roman: "eh",
        targets: &[
            ("\u{1032}", 98, false),
            ("\u{1032}\u{1037}", 94, false),
            ("ယ်", 88, false),
        ],
    },
    RimeRule {
        roman: "ai",
        targets: &[
            ("\u{1032}", 92, false),
            ("\u{1031}", 86, false),
            ("\u{102D}\u{102F}င်", 78, false),
        ],
    },
    RimeRule {
        roman: "ye",
        targets: &[
            ("ည်", 92, false),
            ("ည်\u{1038}", 90, false),
            ("\u{1031}", 82, false),
        ],
    },
    RimeRule {
        roman: "ee",
        targets: &[
            ("\u{102E}\u{1038}", 100, false),
            ("\u{102E}", 96, false),
            ("\u{102D}", 82, false),
        ],
    },
    RimeRule {
        roman: "ii",
        targets: &[
            ("\u{102E}", 98, false),
            ("\u{102E}\u{1038}", 96, false),
            ("\u{102D}", 80, false),
        ],
    },
    RimeRule {
        roman: "uu",
        targets: &[
            ("\u{1030}\u{1038}", 100, false),
            ("\u{1030}", 96, false),
            ("\u{102F}", 82, false),
        ],
    },
    RimeRule {
        roman: "oo",
        targets: &[
            ("\u{1030}\u{1038}", 100, false),
            ("\u{1030}", 96, false),
            ("\u{102F}", 84, false),
            ("\u{102D}\u{102F}", 78, false),
            ("\u{102D}\u{102F}\u{1038}", 76, false),
        ],
    },
    RimeRule {
        roman: "ar",
        targets: &[("{AA}\u{1038}", 98, true), ("{AA}", 98, true)],
    },
    RimeRule {
        roman: "ah",
        targets: &[("{AA}\u{1038}", 94, true), ("{AA}", 90, true)],
    },
    RimeRule {
        roman: "al",
        targets: &[
            ("ယ်", 100, false),
            ("ယ်\u{1038}", 80, false),
            ("\u{1032}", 78, false),
            ("ည်", 72, false),
        ],
    },
    RimeRule {
        roman: "el",
        targets: &[("ယ်", 96, false), ("\u{1032}", 90, false), ("ည်", 75, false)],
    },
    RimeRule {
        roman: "an",
        targets: &[
            ("န်", 100, false),
            ("န်\u{1038}", 94, false),
            ("န့်", 84, false),
            ("မ်", 88, false),
            ("မ်\u{1038}", 88, false),
            ("\u{1036}", 90, false),
        ],
    },
    RimeRule {
        roman: "am",
        targets: &[
            ("မ်", 96, false),
            ("\u{1036}", 96, false),
            ("န်", 88, false),
            ("မ်\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "in",
        targets: &[
            ("င်", 100, false),
            ("င်\u{1038}", 94, false),
            ("င့်", 84, false),
            ("ဉ်", 86, false),
        ],
    },
    RimeRule {
        roman: "un",
        targets: &[
            ("\u{103D}န်", 96, false),
            ("\u{103D}န်\u{1038}", 90, false),
            ("\u{102F}န်", 88, false),
            ("\u{102F}\u{1036}", 84, false),
        ],
    },
    RimeRule {
        roman: "on",
        targets: &[
            ("\u{102F}န်", 94, false),
            ("\u{102F}န်\u{1038}", 90, false),
            ("\u{102F}\u{1036}", 92, false),
            ("\u{102F}\u{1036}\u{1038}", 88, false),
        ],
    },
    RimeRule {
        roman: "at",
        targets: &[("တ်", 100, false), ("ပ်", 94, false), ("က်", 82, false)],
    },
    RimeRule {
        roman: "ap",
        targets: &[("ပ်", 98, false), ("တ်", 82, false)],
    },
    RimeRule {
        roman: "et",
        targets: &[("က်", 100, false), ("တ်", 76, false), ("စ်", 72, false)],
    },
    RimeRule {
        roman: "ek",
        targets: &[("က်", 100, false)],
    },
    RimeRule {
        roman: "it",
        targets: &[("စ်", 100, false), ("\u{102D}တ်", 78, false)],
    },
    RimeRule {
        roman: "ut",
        targets: &[("\u{102F}တ်", 96, false), ("\u{102F}ပ်", 90, false), ("ွတ်", 88, false)],
    },
    RimeRule {
        roman: "up",
        targets: &[("\u{102F}ပ်", 96, false)],
    },
    RimeRule {
        roman: "oh",
        targets: &[
            ("\u{102D}\u{102F}", 96, false),
            ("\u{102D}\u{102F}\u{1038}", 90, false),
            ("\u{102D}\u{102F}ယ်", 86, false),
        ],
    },
    RimeRule {
        roman: "oe",
        targets: &[
            ("\u{102D}\u{102F}\u{1038}", 94, false),
            ("\u{102D}\u{102F}\u{1037}", 92, false),
            ("\u{102D}\u{102F}", 88, false),
            ("\u{102D}\u{102F}ယ်", 86, false),
        ],
    },
    RimeRule {
        roman: "ou",
        targets: &[
            ("\u{102D}\u{102F}", 94, false),
            ("\u{102D}\u{102F}\u{1038}", 90, false),
            ("\u{102D}\u{102F}\u{1037}", 88, false),
        ],
    },
    // Single-vowel rimes
    RimeRule {
        roman: "a",
        targets: &[("", 100, false), ("{AA}", 96, true), ("{AA}\u{1038}", 92, true)],
    },
    RimeRule {
        roman: "i",
        targets: &[
            ("\u{102D}", 100, false),
            ("\u{102E}", 96, false),
            ("\u{102E}\u{1038}", 94, false),
            ("ည်", 64, false),
        ],
    },
    RimeRule {
        roman: "u",
        targets: &[
            ("\u{102F}", 98, false),
            ("\u{1030}", 96, false),
            ("\u{1030}\u{1038}", 94, false),
        ],
    },
    RimeRule {
        roman: "e",
        targets: &[
            ("\u{1031}", 94, false),
            ("\u{1031}\u{1038}", 90, false),
            ("\u{1032}", 88, false),
            ("ယ်", 86, false),
            ("ည်", 82, false),
            ("ည့်", 80, false),
            ("\u{102E}", 76, false),
            ("\u{102E}\u{1038}", 74, false),
            ("\u{102D}", 70, false),
        ],
    },
    RimeRule {
        roman: "o",
        targets: &[
            ("\u{102D}\u{102F}", 100, false),
            ("\u{102D}\u{102F}\u{1037}", 94, false),
            ("\u{102D}\u{102F}\u{1038}", 92, false),
            ("\u{102D}\u{102F}ယ်", 88, false),
            ("\u{102D}\u{102F}လ်", 80, false),
        ],
    },
];

/// Insert medial `-w-` (\u{103D}) in Unicode 16.0 Table 16-4 order: before `\u{103E}` (ha-hto).
fn insert_medial_w(onset: &str) -> String {
    if let Some(stripped) = onset.strip_suffix('\u{103E}') {
        format!("{stripped}\u{103D}\u{103E}")
    } else {
        format!("{onset}\u{103D}")
    }
}

fn uses_tall_aa(onset_with_medials: &str) -> bool {
    matches!(
        onset_with_medials,
        "ခ" | "ဂ" | "င" | "ဒ" | "ပ" | "ဝ" | "ဒွ"
    )
}

fn attach_rime(onset_with_medials: &str, rime_template: &str, uses_aa: bool) -> String {
    if onset_with_medials == "အ" {
        match rime_template {
            "\u{1030}\u{1038}" => return "ဦး".to_string(),
            "\u{1030}" => return "ဦ".to_string(),
            _ => {}
        }
    }

    if !uses_aa {
        return format!("{onset_with_medials}{rime_template}");
    }
    let aa = if uses_tall_aa(onset_with_medials) {
        "\u{102B}"
    } else {
        "\u{102C}"
    };
    let rendered = rime_template.replace("{AA}", aa);
    format!("{onset_with_medials}{rendered}")
}

fn emit_independent_vowels(lower: &str, best: &mut HashMap<String, i32>) {
    let mut insert = |w: &str, s: i32| {
        best.entry(w.to_string())
            .and_modify(|existing| {
                if s > *existing {
                    *existing = s;
                }
            })
            .or_insert(s);
    };

    match lower {
        "u" | "uu" | "oo" => {
            insert("အူ", 184);
            insert("အူး", 182);
            insert("ဥ", 178);
        }
        "i" | "ee" | "ei" | "ii" => {
            insert("ဤ", 180);
            insert("ဣ", 174);
            insert("၏", 182);
        }
        "aye" | "ae" | "ay" | "e" => {
            insert("ဧ", 180);
        }
        "aw" | "aww" | "au" => {
            insert("ဩ", 180);
            insert("ဪ", 176);
        }
        "ywe" => {
            insert("၍", 188);
        }
        _ => {}
    }
}

fn generate_core(
    lower: &str,
    allow_rime_prefix: bool,
    sandhi_context: bool,
    tone_boost: i32,
    best: &mut HashMap<String, i32>,
) {
    emit_independent_vowels(lower, best);

    for onset_rule in ONSET_RULES {
        if !lower.starts_with(onset_rule.roman) {
            continue;
        }
        let after_onset = &lower[onset_rule.roman.len()..];

        let mut medial_splits: Vec<(&str, bool, i32)> = vec![(after_onset, false, 0)];
        if !onset_rule.roman.is_empty()
            && onset_rule.roman != "w"
            && onset_rule.roman != "hw"
            && onset_rule.roman != "wh"
            && after_onset.starts_with('w')
            && after_onset.len() > 1
        {
            medial_splits.push((&after_onset[1..], true, -2));
        }

        for (rime_part, has_w, w_penalty) in medial_splits {
            if rime_part.is_empty() {
                continue;
            }
            for rime_rule in RIME_RULES {
                let (matched, prefix_penalty) = if rime_rule.roman == rime_part {
                    (true, 0)
                } else if allow_rime_prefix
                    && rime_part.len() >= 2
                    && rime_rule.roman.starts_with(rime_part)
                {
                    (true, -18 - ((rime_rule.roman.len() - rime_part.len()) as i32 * 4))
                } else {
                    (false, 0)
                };

                if !matched {
                    continue;
                }

                for &(onset_mm, onset_score, is_sandhi) in onset_rule.targets {
                    let onset_with_medials = if has_w {
                        insert_medial_w(onset_mm)
                    } else {
                        onset_mm.to_string()
                    };
                    let sandhi_bonus = if is_sandhi && sandhi_context { 18 } else { 0 };

                    for &(rime_tpl, rime_score, uses_aa) in rime_rule.targets {
                        if rime_score <= 0 {
                            continue;
                        }
                        let candidate = attach_rime(&onset_with_medials, rime_tpl, uses_aa);
                        let high_tone_bonus = if tone_boost != 0
                            && (candidate.ends_with('\u{1038}')
                                || candidate.ends_with("မ်း")
                                || candidate.ends_with("န်း"))
                        {
                            tone_boost
                        } else {
                            0
                        };
                        let score = onset_score
                            + rime_score
                            + w_penalty
                            + prefix_penalty
                            + sandhi_bonus
                            + high_tone_bonus;

                        best.entry(candidate)
                            .and_modify(|s| {
                                if score > *s {
                                    *s = score;
                                }
                            })
                            .or_insert(score);

                        if onset_mm == "အ" && !has_w && rime_tpl == "\u{1030}\u{1038}" {
                            best.entry("အူး".to_string()).or_insert(score - 12);
                        }
                    }
                }
            }
        }
    }
}

/// Generate scored Myanmar Unicode syllable candidates for a single Romanized syllable.
/// Supports exact matches, rime prefixes, doubled trailing tone letters (e.g. "lann", "sarr"),
/// and voiced consonant sandhi when preceded by a vowel or nasal syllable.
pub fn generate_syllables(
    roman: &str,
    allow_rime_prefix: bool,
    sandhi_context: bool,
) -> Vec<PhoneticCandidate> {
    let lower = roman.trim().to_ascii_lowercase();
    if lower.is_empty() || !lower.bytes().all(|b| b.is_ascii_lowercase()) {
        return Vec::new();
    }

    let mut best: HashMap<String, i32> = HashMap::new();
    generate_core(&lower, allow_rime_prefix, sandhi_context, 0, &mut best);

    // Doubled trailing consonant/vowel tone lengthening (e.g. "lann", "sarr", "yayy", "chinn")
    let bytes = lower.as_bytes();
    if bytes.len() >= 3 && bytes[bytes.len() - 1] == bytes[bytes.len() - 2] {
        let trimmed = &lower[..lower.len() - 1];
        generate_core(trimmed, allow_rime_prefix, sandhi_context, 22, &mut best);
    }

    let mut out: Vec<PhoneticCandidate> = best
        .into_iter()
        .map(|(myanmar, phonetic_score)| PhoneticCandidate {
            myanmar,
            phonetic_score,
        })
        .collect();
    out.sort_by(|a, b| b.phonetic_score.cmp(&a.phonetic_score));
    out
}

/// Returns true if a Myanmar syllable can trigger post-vocalic/nasal voicing sandhi
/// (i.e. non-empty and does not end in a checked glottal stop -က်/-စ်/-တ်/-ပ်).
pub fn triggers_sandhi_context(prev_myanmar: &str) -> bool {
    let trimmed = prev_myanmar.trim();
    if trimmed.is_empty() {
        return false;
    }
    let last = trimmed.chars().next_back();
    let is_stop_final = trimmed.ends_with("က်")
        || trimmed.ends_with("စ်")
        || trimmed.ends_with("တ်")
        || trimmed.ends_with("ပ်");
    !is_stop_final && last.map(|c| matches!(c as u32, 0x1000..=0x109F)).unwrap_or(false)
}
