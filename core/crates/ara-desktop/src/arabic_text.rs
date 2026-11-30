//! Arabic text clean-up helpers for copied text. Pure functions: no files, no
//! network, nothing is read until the caller passes text in.

/// Remove tashkeel (short vowels, shadda, sukun, dagger alef) and tatweel.
pub fn strip_diacritics(s: &str) -> String {
    s.chars()
        .filter(|c| {
            !matches!(*c,
                '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{06D6}'..='\u{06DC}'
                | '\u{06DF}'..='\u{06E4}' | '\u{06E7}' | '\u{06E8}' | '\u{06EA}'..='\u{06ED}'
                | '\u{0640}')
        })
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Digits {
    /// 0123456789
    Western,
    /// ٠١٢٣٤٥٦٧٨٩
    ArabicIndic,
}

/// Convert every digit (Western, Arabic-Indic or Persian) to one style.
pub fn convert_digits(s: &str, to: Digits) -> String {
    s.chars()
        .map(|c| {
            let v = match c {
                '0'..='9' => Some(c as u32 - '0' as u32),
                '\u{0660}'..='\u{0669}' => Some(c as u32 - 0x0660),
                '\u{06F0}'..='\u{06F9}' => Some(c as u32 - 0x06F0),
                _ => None,
            };
            match (v, to) {
                (Some(n), Digits::Western) => char::from_digit(n, 10).unwrap(),
                (Some(n), Digits::ArabicIndic) => char::from_u32(0x0660 + n).unwrap(),
                (None, _) => c,
            }
        })
        .collect()
}

/// Unify letter variants that make search and matching fail: alef forms to
/// bare alef, alef maqsura to ya, Persian ya/kaf to Arabic ya/kaf, ta marbuta
/// is left alone (changing it changes meaning).
pub fn normalize_letters(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            '\u{0622}' | '\u{0623}' | '\u{0625}' | '\u{0671}' => '\u{0627}',
            '\u{0649}' | '\u{06CC}' => '\u{064A}',
            '\u{06A9}' => '\u{0643}',
            _ => c,
        })
        .collect()
}

/// Replace Arabic presentation-form glyphs (U+FB50..U+FEFF, what a PDF copy
/// often gives, and often in visual order) with their base letters. Only the
/// common isolated/initial/medial/final letter forms are mapped; anything
/// else is left as is. Returns the text and whether anything changed.
pub fn fold_presentation_forms(s: &str) -> (String, bool) {
    let mut changed = false;
    let out: String = s
        .chars()
        .map(|c| match presentation_base(c) {
            Some(b) => {
                changed = true;
                b
            }
            None => c,
        })
        .collect();
    (out, changed)
}

fn presentation_base(c: char) -> Option<char> {
    let u = c as u32;
    // Arabic Presentation Forms-B, the main letters (isolated, final, initial, medial).
    const B: &[(u32, u32, char)] = &[
        (0xFE80, 0xFE80, '\u{0621}'),
        (0xFE81, 0xFE82, '\u{0622}'),
        (0xFE83, 0xFE84, '\u{0623}'),
        (0xFE85, 0xFE86, '\u{0624}'),
        (0xFE87, 0xFE88, '\u{0625}'),
        (0xFE89, 0xFE8C, '\u{0626}'),
        (0xFE8D, 0xFE8E, '\u{0627}'),
        (0xFE8F, 0xFE92, '\u{0628}'),
        (0xFE93, 0xFE94, '\u{0629}'),
        (0xFE95, 0xFE98, '\u{062A}'),
        (0xFE99, 0xFE9C, '\u{062B}'),
        (0xFE9D, 0xFEA0, '\u{062C}'),
        (0xFEA1, 0xFEA4, '\u{062D}'),
        (0xFEA5, 0xFEA8, '\u{062E}'),
        (0xFEA9, 0xFEAA, '\u{062F}'),
        (0xFEAB, 0xFEAC, '\u{0630}'),
        (0xFEAD, 0xFEAE, '\u{0631}'),
        (0xFEAF, 0xFEB0, '\u{0632}'),
        (0xFEB1, 0xFEB4, '\u{0633}'),
        (0xFEB5, 0xFEB8, '\u{0634}'),
        (0xFEB9, 0xFEBC, '\u{0635}'),
        (0xFEBD, 0xFEC0, '\u{0636}'),
        (0xFEC1, 0xFEC4, '\u{0637}'),
        (0xFEC5, 0xFEC8, '\u{0638}'),
        (0xFEC9, 0xFECC, '\u{0639}'),
        (0xFECD, 0xFED0, '\u{063A}'),
        (0xFED1, 0xFED4, '\u{0641}'),
        (0xFED5, 0xFED8, '\u{0642}'),
        (0xFED9, 0xFEDC, '\u{0643}'),
        (0xFEDD, 0xFEE0, '\u{0644}'),
        (0xFEE1, 0xFEE4, '\u{0645}'),
        (0xFEE5, 0xFEE8, '\u{0646}'),
        (0xFEE9, 0xFEEC, '\u{0647}'),
        (0xFEED, 0xFEEE, '\u{0648}'),
        (0xFEEF, 0xFEF0, '\u{0649}'),
        (0xFEF1, 0xFEF4, '\u{064A}'),
    ];
    B.iter().find(|(lo, hi, _)| u >= *lo && u <= *hi).map(|(_, _, b)| *b)
}

/// Wrap each run of Latin text or digits inside Arabic text with a right-to-left
/// mark, so a number or a name does not jump to the wrong side of the line
/// when pasted somewhere else.
pub fn mark_mixed_direction(s: &str) -> String {
    let is_ar = |c: char| matches!(c, '\u{0600}'..='\u{06FF}' | '\u{0750}'..='\u{077F}');
    let has_ar = s.chars().any(is_ar);
    if !has_ar {
        return s.to_string();
    }
    // A run is Latin letters/digits, joined by a single space or . , - / :
    // between them. The mark goes right after the run's last letter or digit.
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(s.len() + 8);
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_alphanumeric() {
            let mut end = i; // last alphanumeric index of the run
            let mut j = i + 1;
            while j < chars.len() {
                if chars[j].is_ascii_alphanumeric() {
                    end = j;
                    j += 1;
                } else if matches!(chars[j], ' ' | '.' | ',' | '-' | '/' | ':')
                    && j + 1 < chars.len()
                    && chars[j + 1].is_ascii_alphanumeric()
                {
                    j += 1;
                } else {
                    break;
                }
            }
            out.extend(&chars[i..=end]);
            out.push('\u{200F}');
            i = end + 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diacritics_and_tatweel_are_removed_and_letters_stay() {
        assert_eq!(strip_diacritics("مُحَمَّدٌ"), "محمد");
        assert_eq!(strip_diacritics("كتــــاب"), "كتاب");
        assert_eq!(strip_diacritics("hello"), "hello");
    }

    #[test]
    fn digits_convert_both_ways_and_leave_other_text() {
        assert_eq!(convert_digits("رقم 123 و ۴۵", Digits::ArabicIndic), "رقم ١٢٣ و ٤٥");
        assert_eq!(convert_digits("رقم ١٢٣ و ٤٥", Digits::Western), "رقم 123 و 45");
        assert_eq!(convert_digits("a-1", Digits::Western), "a-1");
    }

    #[test]
    fn letter_variants_are_unified_but_ta_marbuta_is_kept() {
        assert_eq!(normalize_letters("أحمد إبراهيم آمنة"), "احمد ابراهيم امنة");
        assert_eq!(normalize_letters("على مصطفى"), "علي مصطفي");
        assert_eq!(normalize_letters("مدرسة"), "مدرسة");
    }

    #[test]
    fn presentation_forms_fold_to_base_letters() {
        let (t, changed) = fold_presentation_forms("\u{FE8D}\u{FEE0}\u{FECC}\u{FEAD}\u{FE91}\u{FE94}");
        assert!(changed);
        assert_eq!(t, "العربة");
        let (t2, c2) = fold_presentation_forms("عادي");
        assert!(!c2);
        assert_eq!(t2, "عادي");
    }

    #[test]
    fn a_latin_run_inside_arabic_gets_a_direction_mark_and_pure_text_is_untouched() {
        assert_eq!(mark_mixed_direction("hello world"), "hello world");
        assert_eq!(mark_mixed_direction("مرحبا"), "مرحبا");
        let m = mark_mixed_direction("اتصل بـ ARA2 الآن");
        assert_eq!(m, "اتصل بـ ARA2\u{200F} الآن");
        assert_eq!(mark_mixed_direction("رقم 12 و AB-7"), "رقم 12\u{200F} و AB-7\u{200F}");
    }
}
