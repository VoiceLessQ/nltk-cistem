//! CLI / differential-test driver. `argv[1]` selects the operation:
//! `stem` | `stem-ci` | `seg` | `seg-ci`. Stems/segments stdin words, one per line.
//! `seg` outputs `stem<TAB>rest`.

use std::io::{self, BufRead, Write};

use nltk_cistem::Cistem;

fn main() -> io::Result<()> {
    let op = std::env::args().nth(1).unwrap_or_else(|| "stem".to_string());
    let (segment, ci) = match op.as_str() {
        "stem" => (false, false),
        "stem-ci" => (false, true),
        "seg" => (true, false),
        "seg-ci" => (true, true),
        _ => {
            eprintln!("usage: nltk-cistem <stem|stem-ci|seg|seg-ci>");
            std::process::exit(2);
        }
    };
    let stemmer = Cistem::new(ci);

    let stdin = io::stdin();
    let mut out = io::BufWriter::new(io::stdout().lock());
    for line in stdin.lock().lines() {
        let word = line?;
        let word = word.trim_end_matches('\r');
        if segment {
            let (s, r) = stemmer.segment(word);
            writeln!(out, "{s}\t{r}")?;
        } else {
            writeln!(out, "{}", stemmer.stem(word))?;
        }
    }
    Ok(())
}
