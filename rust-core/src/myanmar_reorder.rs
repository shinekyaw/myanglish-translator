/// Bagan / Gboard / MBoard-style direct Myanmar Unicode composition, reordering, and deletion.
///
/// Mirrors canonical Myanmar Unicode ordering and Gboard/MyanSan interaction sequences:
/// - Pre-base vowel `ေ` (`\u{1031}`) inserts `\u{200C}ေ` when standalone, then reorders after
///   the following consonant / consonant stack / kinzi (`င်္`).
/// - Pre-base `ေ` + stack: `ေ` + `ဏ` + `္` + `ဏ` -> `ဏ္ဏေ`.
/// - Smart `ဥ` conversions: `ဥ + ိ/ီ` -> `ဦ`; `ေ + ဥ` -> `ဉေ`; `ဥ + mark` -> `ဉ + mark`.
/// - MyanSan letter combos: `စ + ျ` -> `ဈ`; `သ + ြ` -> `ဩ`; `ဩော်` -> `ဪ`.
/// - Conflict replacement (`ိ`/`ီ`, `ု`/`ူ`, etc.) and canonical ordering of medials, vowels, signs.
/// - Tall `ါ` vs round `ာ` auto-selection (`correctAA`), respecting `{ခ, ဂ, င, ဒ, ပ, ဝ}` + `ဒွါ`,
///   stacked upper consonants, and late medial insertions.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReorderEdit {
    pub delete_utf16: u32,
    pub insert_text: String,
}

const UNBOUND_E: &str = "\u{200C}\u{1031}";
const KINZI_E: &str = "\u{1004}\u{103A}\u{1039}\u{1031}";
const ZWNJ: char = '\u{200C}';

fn is_base(c: char) -> bool {
    matches!(c as u32, 0x1000..=0x102A | 0x103F)
}

fn can_compose(key: &str) -> bool {
    key.chars()
        .next()
        .map(|c| matches!(c as u32, 0x1000..=0x103F | 0x1050..=0x1059))
        .unwrap_or(false)
}

fn is_medial(c: char) -> bool {
    matches!(c as u32, 0x103B..=0x103E)
}

fn is_editable_mark(c: char) -> bool {
    matches!(
        c,
        'ျ' | 'ြ' | 'ွ' | 'ှ' | 'ိ' | 'ီ' | 'ု' | 'ူ' | 'ဲ' | 'ံ' | '့' | 'ေ' | '်'
    )
}

fn replaced_marks(incoming: char) -> &'static [char] {
    match incoming {
        'ျ' => &['ျ'],
        'ြ' => &['ြ'],
        'ွ' => &['ွ'],
        'ှ' => &['ှ'],
        'ိ' | 'ီ' => &['ိ', 'ီ', 'ဲ', '်'],
        'ု' | 'ူ' => &['ု', 'ူ'],
        'ဲ' | '်' => &['ိ', 'ီ', 'ဲ', 'ံ', '်'],
        'ံ' => &['ဲ', 'ံ', '်'],
        _ => &[],
    }
}

fn moves_before(incoming: char, previous: char) -> bool {
    match incoming {
        'ျ' => matches!(
            previous,
            'ြ' | 'ွ' | 'ှ' | 'ေ' | 'ိ' | 'ီ' | 'ု' | 'ူ' | 'ဲ' | 'ံ' | '့' | 'ါ' | 'ာ'
        ),
        'ြ' => matches!(
            previous,
            'ွ' | 'ှ' | 'ေ' | 'ိ' | 'ီ' | 'ု' | 'ူ' | 'ဲ' | 'ံ' | '့' | 'ါ' | 'ာ'
        ),
        'ွ' => matches!(
            previous,
            'ှ' | 'ေ' | 'ိ' | 'ီ' | 'ု' | 'ူ' | 'ဲ' | 'ံ' | '့' | 'ါ' | 'ာ'
        ),
        'ှ' => matches!(
            previous,
            'ေ' | 'ိ' | 'ီ' | 'ု' | 'ူ' | 'ဲ' | 'ံ' | '့' | 'ါ' | 'ာ' | '်'
        ),
        'ိ' | 'ီ' => matches!(previous, 'ု' | 'ူ' | 'ံ' | '့'),
        'ု' | 'ူ' => matches!(previous, 'ဲ' | 'ံ' | '့'),
        'ဲ' | 'ံ' => previous == '့',
        '့' => previous == '်',
        '်' => matches!(previous, 'ျ' | 'ြ' | 'ွ' | 'ေ' | 'ု' | 'ူ'),
        _ => false,
    }
}

fn is_tall_aa_base(c: char) -> bool {
    matches!(c, 'ခ' | 'ဂ' | 'င' | 'ဒ' | 'ပ' | 'ဝ')
}

fn pending_stack_base(text: &str) -> Option<char> {
    let tail: Vec<char> = text.chars().rev().take(4).collect();
    if tail.len() == 4
        && tail[3] == ZWNJ
        && tail[2] == 'ေ'
        && is_base(tail[1])
        && tail[0] == '္'
    {
        Some(tail[1])
    } else {
        None
    }
}

fn starts_new_segment(active: &str, key: &str) -> bool {
    if active.is_empty() {
        return false;
    }
    if key == "ေ" {
        return true;
    }
    let Some(first) = key.chars().next() else {
        return false;
    };
    if !is_base(first) {
        return false;
    }
    active != UNBOUND_E && !active.ends_with('္') && !active.ends_with(KINZI_E)
}

fn correct_aa_at(text: &mut String, vowel_byte_idx: usize, preceding_text: &str) {
    let prefix = &text[..vowel_byte_idx];
    let left = if prefix.chars().next().map(is_base).unwrap_or(false) {
        prefix.to_string()
    } else {
        format!("{preceding_text}{prefix}")
    };

    let mut rev = left.chars().rev().peekable();
    if rev.peek() == Some(&'ေ') {
        rev.next();
    }
    let mut medials: Vec<char> = Vec::new();
    while let Some(&c) = rev.peek() {
        if is_medial(c) {
            medials.push(c);
            rev.next();
        } else {
            break;
        }
    }

    let Some(mut base) = rev.next() else {
        return;
    };
    if !(matches!(base as u32, 0x1000..=0x1021) || base == 'ဿ' || base == 'ဩ') {
        return;
    }

    while rev.peek() == Some(&'္') {
        rev.next();
        if let Some(&upper) = rev.peek() {
            if is_base(upper) {
                rev.next();
                if (upper == 'ပ' && base == 'ပ') || (upper == 'ဏ' && base == 'ဍ') {
                    return;
                }
                base = upper;
                continue;
            }
        }
        break;
    }

    let tall = if medials.is_empty() {
        is_tall_aa_base(base)
    } else {
        base == 'ဒ' && medials == ['ွ']
    };
    let desired = if tall { 'ါ' } else { 'ာ' };

    let current = text[vowel_byte_idx..].chars().next();
    if let Some(cur) = current {
        if (cur == 'ါ' || cur == 'ာ') && cur != desired {
            let end = vowel_byte_idx + cur.len_utf8();
            let mut s = desired.to_string();
            s.push_str(&text[end..]);
            text.replace_range(vowel_byte_idx.., &s);
        }
    }
}

fn replace_char_suffix(text: &mut String, char_count: usize, replacement: &str) {
    let total = text.chars().count();
    let keep = total.saturating_sub(char_count);
    let cut_byte = text
        .char_indices()
        .nth(keep)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    text.truncate(cut_byte);
    text.push_str(replacement);
}

fn append_scalar(text: &mut String, scalar: char) {
    let base_incoming = is_base(scalar);
    if base_incoming && text == UNBOUND_E {
        let ch = if scalar == 'ဥ' { 'ဉ' } else { scalar };
        *text = format!("{ch}ေ");
        return;
    }
    if base_incoming && text.ends_with(KINZI_E) {
        replace_char_suffix(text, 1, &format!("{scalar}ေ"));
        return;
    }
    if scalar == '္' {
        let chars: Vec<char> = text.chars().collect();
        if chars.len() >= 2 && chars[chars.len() - 1] == 'ေ' && is_base(chars[chars.len() - 2]) {
            let b = chars[chars.len() - 2];
            replace_char_suffix(text, 2, &format!("{ZWNJ}ေ{b}္"));
            return;
        }
    }
    if base_incoming {
        if let Some(stack_base) = pending_stack_base(text) {
            replace_char_suffix(text, 4, &format!("{stack_base}္{scalar}ေ"));
            return;
        }
    }
    if text == "ဥ" {
        if scalar == 'ိ' || scalar == 'ီ' {
            *text = "ဦ".to_string();
            return;
        }
        if matches!(scalar, 'ျ' | 'ြ' | 'ွ' | 'ှ' | 'ဲ' | 'ါ' | 'ာ' | '္' | '်') {
            *text = "ဉ".to_string();
        }
    }

    if !text.chars().next().map(is_base).unwrap_or(false) {
        text.push(scalar);
        return;
    }

    let medial = is_medial(scalar);
    let closed = text.contains('ါ')
        || text.contains('ာ')
        || text.contains("့်")
        || text.contains("့့");
    let ends_spelling = text.ends_with("့်") || text.ends_with("့့");

    if (closed && !medial) || ends_spelling {
        text.push(scalar);
    } else {
        let conflicts = replaced_marks(scalar);
        if !conflicts.is_empty() {
            let mut chars: Vec<char> = text.chars().collect();
            let mut idx = chars.len();
            while idx > 0 {
                let mark = chars[idx - 1];
                if !is_editable_mark(mark) {
                    break;
                }
                if conflicts.contains(&mark) {
                    chars.remove(idx - 1);
                }
                idx -= 1;
            }
            *text = chars.into_iter().collect();
        }

        let mut chars: Vec<char> = text.chars().collect();
        let mut pos = chars.len();
        while pos > 0 && moves_before(scalar, chars[pos - 1]) {
            pos -= 1;
        }
        chars.insert(pos, scalar);
        *text = chars.into_iter().collect();
    }

    // MyanSan single-letter combinations
    match scalar {
        'ျ' => {
            if let Some(idx) = text.rfind('ျ') {
                if let Some((prev_byte, prev_ch)) = text[..idx].char_indices().next_back() {
                    if prev_ch == 'စ' {
                        let end = idx + 'ျ'.len_utf8();
                        text.replace_range(prev_byte..end, "ဈ");
                    }
                }
            }
        }
        'ြ' => {
            if let Some(idx) = text.rfind('ြ') {
                if let Some((prev_byte, prev_ch)) = text[..idx].char_indices().next_back() {
                    if prev_ch == 'သ' {
                        let end = idx + 'ြ'.len_utf8();
                        text.replace_range(prev_byte..end, "ဩ");
                    }
                }
            }
        }
        '်' if text.ends_with("ဩော်") => {
            replace_char_suffix(text, 4, "ဪ");
        }
        _ => {}
    }
}

fn append_key_to_segment(text: &mut String, key: &str, preceding_text: &str) {
    if key == "ေ" {
        text.push_str(UNBOUND_E);
        return;
    }
    if key.chars().count() > 1
        && text == UNBOUND_E
        && key.chars().next().map(is_base).unwrap_or(false)
    {
        *text = format!("{key}ေ");
        return;
    }
    if key.chars().count() > 1 && pending_stack_base(text).is_some() {
        text.push_str(key);
        return;
    }
    for scalar in key.chars() {
        append_scalar(text, scalar);
        if scalar == 'ါ' || scalar == 'ာ' {
            if let Some((byte_idx, _)) = text.char_indices().next_back() {
                correct_aa_at(text, byte_idx, preceding_text);
            }
        } else if is_medial(scalar) {
            // A late medial can move before the vowel and flip ါ <-> ာ.
            let found = text
                .char_indices()
                .rev()
                .find(|&(_, c)| c != '့' && c != 'း' && c != '်');
            if let Some((vowel_idx, ch)) = found {
                if ch == 'ါ' || ch == 'ာ' {
                    correct_aa_at(text, vowel_idx, preceding_text);
                }
            }
        }
    }
}

/// Extract the trailing active Myanmar segment before cursor (`(byte_start, slice)`).
fn active_segment_slice(before_cursor: &str) -> (usize, &str) {
    if before_cursor.ends_with(UNBOUND_E) {
        let start = before_cursor.len() - UNBOUND_E.len();
        return (start, &before_cursor[start..]);
    }
    if pending_stack_base(before_cursor).is_some() {
        let byte_start = before_cursor
            .char_indices()
            .rev()
            .nth(3)
            .map(|(i, _)| i)
            .unwrap_or(0);
        return (byte_start, &before_cursor[byte_start..]);
    }
    if before_cursor.ends_with(KINZI_E) {
        let start = before_cursor.len() - KINZI_E.len();
        return (start, &before_cursor[start..]);
    }

    let chars: Vec<(usize, char)> = before_cursor.char_indices().collect();
    if chars.is_empty() {
        return (0, "");
    }
    let mut start_idx = chars.len();
    let mut count = 0;
    while start_idx > 0 && count < 14 {
        let (_, c) = chars[start_idx - 1];
        if c == ZWNJ || !matches!(c as u32, 0x1000..=0x103F | 0x1050..=0x1059) {
            break;
        }
        start_idx -= 1;
        count += 1;
        if is_base(c) {
            if start_idx > 0 && chars[start_idx - 1].1 == '္' {
                continue;
            }
            break;
        }
    }
    let byte_start = chars
        .get(start_idx)
        .map(|(idx, _)| *idx)
        .unwrap_or(before_cursor.len());
    (byte_start, &before_cursor[byte_start..])
}

/// Process a direct Myanmar key press against the text immediately before the cursor.
pub fn process_direct_key(before_cursor: &str, key: &str) -> ReorderEdit {
    if key.is_empty() {
        return ReorderEdit {
            delete_utf16: 0,
            insert_text: String::new(),
        };
    }
    if !can_compose(key) {
        return ReorderEdit {
            delete_utf16: 0,
            insert_text: key.to_string(),
        };
    }

    let (seg_start, seg) = active_segment_slice(before_cursor);
    if seg.is_empty() || starts_new_segment(seg, key) {
        let mut fresh = String::new();
        append_key_to_segment(&mut fresh, key, before_cursor);
        return ReorderEdit {
            delete_utf16: 0,
            insert_text: fresh,
        };
    }

    let preceding = &before_cursor[..seg_start];
    let mut updated = seg.to_string();
    append_key_to_segment(&mut updated, key, preceding);

    if updated == seg {
        return ReorderEdit {
            delete_utf16: 0,
            insert_text: String::new(),
        };
    }

    let common_bytes = seg
        .char_indices()
        .zip(updated.chars())
        .take_while(|((_, a), b)| a == b)
        .map(|((idx, a), _)| idx + a.len_utf8())
        .last()
        .unwrap_or(0);

    let delete_utf16 = seg[common_bytes..].encode_utf16().count() as u32;
    let insert_text = updated[common_bytes..].to_string();
    ReorderEdit {
        delete_utf16,
        insert_text,
    }
}

/// Compute UTF-16 code units to delete on a single Backspace in direct Myanmar mode.
pub fn backspace_utf16_count(before_cursor: &str) -> u32 {
    if before_cursor.ends_with(UNBOUND_E) {
        return UNBOUND_E.encode_utf16().count() as u32;
    }
    let mut chars = before_cursor.chars();
    let Some(last) = chars.next_back() else {
        return 0;
    };
    let mut count = last.len_utf16() as u32;
    if is_base(last) && chars.next_back() == Some('္') {
        count += 1;
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    fn type_seq(keys: &[&str]) -> String {
        let mut buf = String::new();
        for &k in keys {
            let edit = process_direct_key(&buf, k);
            if edit.delete_utf16 > 0 {
                let mut utf16: Vec<u16> = buf.encode_utf16().collect();
                let new_len = utf16.len().saturating_sub(edit.delete_utf16 as usize);
                utf16.truncate(new_len);
                buf = String::from_utf16(&utf16).unwrap();
            }
            buf.push_str(&edit.insert_text);
        }
        buf
    }

    #[test]
    fn mboard_reference_sequences() {
        assert_eq!(
            type_seq(&["ေ", "က", "ျ", "ာ", "င", "်", "း"]),
            "ကျောင်း"
        );
        assert_eq!(type_seq(&["င", "်", "္", "က"]), "င်္က");
        assert_eq!(type_seq(&["င်္", "က"]), "င်္က");
        assert_eq!(type_seq(&["က", "္", "က"]), "က္က");
        assert_eq!(type_seq(&["ေ", "ဏ", "္", "ဏ"]), "ဏ္ဏေ");
        assert_eq!(type_seq(&["ေ", "က", "ွ", "ြ", "း"]), "ကြွေး");
        assert_eq!(type_seq(&["ေ", "က", "ြ", "ွ", "း"]), "ကြွေး");
        assert_eq!(type_seq(&["က", "ိ", "ု"]), "ကို");
        assert_eq!(type_seq(&["က", "ု", "ိ"]), "ကို");
        assert_eq!(type_seq(&["က", "့", "ု", "ိ"]), "ကို့");
        assert_eq!(type_seq(&["ခ", "ြ", "ံ", "ု"]), "ခြုံ");
        assert_eq!(type_seq(&["ခ", "ြ", "ုံ"]), "ခြုံ");
        assert_eq!(type_seq(&["ပ", "ု", "ေ", "ဏ", "္", "ဏ", "း", "မ"]), "ပုဏ္ဏေးမ");
    }

    #[test]
    fn mboard_myansan_letter_combos_and_correct_aa() {
        assert_eq!(type_seq(&["စ", "ျ"]), "ဈ");
        assert_eq!(type_seq(&["ေ", "စ", "ျ"]), "ဈေ");
        assert_eq!(type_seq(&["ဥ", "ီ"]), "ဦ");
        assert_eq!(type_seq(&["ေ", "ဥ"]), "ဉေ");
        assert_eq!(type_seq(&["ေ", "သ", "ြ", "ာ", "်"]), "ဪ");
        assert_eq!(type_seq(&["ပ", "ာ"]), "ပါ");
        assert_eq!(type_seq(&["ပ", "ါ", "ြ"]), "ပြာ");
        assert_eq!(type_seq(&["ဒ", "ွ", "ာ"]), "ဒွါ");
    }

    #[test]
    fn unbound_e_inserts_zwnj_and_deletes_cleanly() {
        let first = process_direct_key("", "ေ");
        assert_eq!(first.insert_text, "\u{200C}ေ");
        assert_eq!(backspace_utf16_count("\u{200C}ေ"), 2);
    }
}
