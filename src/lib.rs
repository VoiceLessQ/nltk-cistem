//! NLTK's CISTEM stemmer for German, ported to Rust.
//!
//! A faithful port of `nltk.stem.cistem.Cistem` (Weissweiler & Fraser 2017, the
//! official implementation). The `re`-based substitutions are reimplemented as
//! hand-written passes so the crate has no dependencies.
//!
//! ```
//! use nltk_cistem::Cistem;
//! let st = Cistem::new(false);
//! assert_eq!(st.stem("Speicherbehältern"), "speicherbehalt");
//! assert_eq!(st.segment("Grenzpostens"), ("grenzpost".to_string(), "ens".to_string()));
//! ```
//!
//! Ported from NLTK (Apache-2.0).

/// The CISTEM German stemmer.
pub struct Cistem {
    case_insensitive: bool,
}

impl Cistem {
    /// Create a stemmer. `case_insensitive` helps only when input may be wrongly
    /// upper-cased; for correctly-cased or all-lowercase text, leave it `false`.
    pub fn new(case_insensitive: bool) -> Self {
        Cistem { case_insensitive }
    }

    /// Stem `word`.
    pub fn stem(&self, word: &str) -> String {
        if word.is_empty() {
            return String::new();
        }
        let upper = word.chars().next().unwrap().is_uppercase();
        let mut w = word.to_lowercase();
        w = w
            .replace('ü', "u")
            .replace('ö', "o")
            .replace('ä', "a")
            .replace('ß', "ss");

        // strip_ge: ^ge(.{4,}) -> drop a leading "ge" when >= 4 chars follow.
        let chars: Vec<char> = w.chars().collect();
        if chars.len() >= 6 && chars[0] == 'g' && chars[1] == 'e' {
            w = chars[2..].iter().collect();
        }

        self.segment_inner(&w, upper).0
    }

    /// Like [`Cistem::stem`] but also returns the removed suffix, with stem+suffix
    /// reconstructing the (lower-cased) input. Umlauts are preserved here.
    pub fn segment(&self, word: &str) -> (String, String) {
        if word.is_empty() {
            return (String::new(), String::new());
        }
        let upper = word.chars().next().unwrap().is_uppercase();
        let w = word.to_lowercase();
        self.segment_inner(&w, upper)
    }

    fn segment_inner(&self, word: &str, upper: bool) -> (String, String) {
        let word_copy: Vec<char> = word.chars().collect();
        let mut chars: Vec<char> = replace_to(word).chars().collect();
        let mut rest_length = 0usize;

        while chars.len() > 3 {
            let has_nl = *chars.last().unwrap() == '\n';
            let j = if has_nl { chars.len() - 2 } else { chars.len() - 1 };

            if chars.len() > 5 {
                if matches!(chars[j], 'm' | 'r') && chars[j - 1] == 'e' {
                    strip(&mut chars, 2);
                    rest_length += 2;
                    continue;
                }
                if chars[j] == 'd' && chars[j - 1] == 'n' {
                    strip(&mut chars, 2);
                    rest_length += 2;
                    continue;
                }
            }

            if (!upper || self.case_insensitive) && chars[j] == 't' {
                strip(&mut chars, 1);
                rest_length += 1;
                continue;
            }

            if matches!(chars[j], 'e' | 's' | 'n') {
                strip(&mut chars, 1);
                rest_length += 1;
            } else {
                break;
            }
        }

        let stem: String = chars.iter().collect();
        let stem = replace_back(&stem);
        let rest: String = if rest_length > 0 {
            word_copy[word_copy.len() - rest_length..].iter().collect()
        } else {
            String::new()
        };
        (stem, rest)
    }
}

/// Remove `count` characters from the end, preserving a single trailing newline.
fn strip(chars: &mut Vec<char>, count: usize) {
    if *chars.last().unwrap() == '\n' {
        let nl = chars.pop().unwrap();
        chars.truncate(chars.len() - count);
        chars.push(nl);
    } else {
        chars.truncate(chars.len() - count);
    }
}

/// `replace_to`: sch->$, ei->%, ie->&, then collapse a doubled char `cc` to `c*`.
fn replace_to(word: &str) -> String {
    let s = word.replace("sch", "$").replace("ei", "%").replace("ie", "&");
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i] == chars[i + 1] && chars[i] != '\n' {
            out.push(chars[i]);
            out.push('*');
            i += 2;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}

/// `replace_back`: expand `c*` to `cc`, then %->ei, &->ie, $->sch.
fn replace_back(word: &str) -> String {
    let chars: Vec<char> = word.chars().collect();
    let mut s = String::with_capacity(chars.len());
    let mut i = 0;
    while i < chars.len() {
        if i + 1 < chars.len() && chars[i + 1] == '*' && chars[i] != '\n' {
            s.push(chars[i]);
            s.push(chars[i]);
            i += 2;
        } else {
            s.push(chars[i]);
            i += 1;
        }
    }
    s.replace('%', "ei").replace('&', "ie").replace('$', "sch")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(a: &str, b: &str) -> (String, String) {
        (a.to_string(), b.to_string())
    }

    #[test]
    fn stem_doctest() {
        let st = Cistem::new(false);
        assert_eq!(st.stem("Speicherbehältern"), "speicherbehalt");
        assert_eq!(st.stem("Grenzpostens"), "grenzpost");
        assert_eq!(st.stem("Ausgefeiltere"), "ausgefeilt");

        let ci = Cistem::new(true);
        assert_eq!(ci.stem("Speicherbehältern"), "speicherbehal");
        assert_eq!(ci.stem("Grenzpostens"), "grenzpo");
        assert_eq!(ci.stem("Ausgefeiltere"), "ausgefeil");
    }

    #[test]
    fn segment_doctest() {
        let st = Cistem::new(false);
        assert_eq!(st.segment("Speicherbehältern"), seg("speicherbehält", "ern"));
        assert_eq!(st.segment("Grenzpostens"), seg("grenzpost", "ens"));
        assert_eq!(st.segment("Ausgefeiltere"), seg("ausgefeilt", "ere"));

        let ci = Cistem::new(true);
        assert_eq!(ci.segment("Speicherbehältern"), seg("speicherbehäl", "tern"));
        assert_eq!(ci.segment("Grenzpostens"), seg("grenzpo", "stens"));
        assert_eq!(ci.segment("Ausgefeiltere"), seg("ausgefeil", "tere"));
    }
}
