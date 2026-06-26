# nltk-cistem

[![crates.io](https://img.shields.io/crates/v/nltk-cistem.svg)](https://crates.io/crates/nltk-cistem)

A faithful Rust port of NLTK's CISTEM stemmer for German
(`nltk.stem.cistem.Cistem`), dependency-free and verified against NLTK.

CISTEM (Weissweiler & Fraser, 2017) is a fast, high-quality German stemmer. This is
a pure-Rust port of the official implementation, with output identical to NLTK's.

```rust
use nltk_cistem::Cistem;

let st = Cistem::new(false);
assert_eq!(st.stem("Speicherbehältern"), "speicherbehalt");

// segment() also returns the removed suffix (umlauts preserved).
assert_eq!(
    st.segment("Grenzpostens"),
    ("grenzpost".to_string(), "ens".to_string())
);
```

## Case sensitivity

`Cistem::new(case_insensitive)`. Case-insensitive stemming helps only when words may
be wrongly upper-cased; for correctly-cased or all-lowercase text, `false` gives the
best results (it's the NLTK default).

## Verification

Differential-tested against Python `nltk`'s `Cistem`: 60,000+ words (English words,
German-flavoured synthetic tokens with umlauts/digraphs/doubled letters, random
casing, plus the doctest words) across `stem` and `segment` in both casings, zero
mismatches.

Ported from NLTK (Apache-2.0).
