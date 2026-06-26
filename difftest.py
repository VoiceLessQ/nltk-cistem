"""Differential test: the built binary vs NLTK's Cistem (stem + segment, both casings).

NLTK is the oracle. The corpus mixes English words, German-flavoured synthetic tokens
(umlauts, sch/ei/ie digraphs, doubled letters, ge- prefixes), random casing, and the
doctest words, to exercise every substitution and stripping path.

Usage: python difftest.py [path-to-binary]
Exits non-zero on any mismatch.
"""
import os
import random
import subprocess
import sys

import nltk

try:
    nltk.data.find("corpora/words")
except LookupError:
    nltk.download("words", quiet=True)

from nltk.corpus import words as nltk_words
from nltk.stem.cistem import Cistem

random.seed(20260626)

LETTERS = "abcdefghijklmnopqrstuvwxyz"
FRAGMENTS = list(LETTERS) + ["ä", "ö", "ü", "ß", "sch", "ei", "ie", "ll", "mm", "tt", "ss", "nn"]
DOCTEST = ["Speicherbehältern", "Grenzpostens", "Ausgefeiltere", "gespielt", "gehen", "geben"]


def synth_token():
    n = random.randint(1, 8)
    w = "".join(random.choice(FRAGMENTS) for _ in range(n))
    if random.random() < 0.2:
        w = "ge" + w
    if random.random() < 0.5 and w:
        w = w[0].upper() + w[1:]
    return w


def build_corpus():
    out = list(DOCTEST)
    for w in random.sample(nltk_words.words(), 40000):
        out.append(w if random.random() < 0.5 else w.capitalize())
    out += [synth_token() for _ in range(20000)]
    return [w for w in out if w]


def find_binary():
    if len(sys.argv) > 1:
        return sys.argv[1]
    exe = "nltk-cistem.exe" if os.name == "nt" else "nltk-cistem"
    for profile in ("release", "debug"):
        path = os.path.join("target", profile, exe)
        if os.path.exists(path):
            return path
    sys.exit("binary not found; build it first (cargo build --release)")


def run(binary, op, stdin):
    proc = subprocess.run(
        [binary, op], input=stdin, capture_output=True, text=True, encoding="utf-8"
    )
    if proc.returncode != 0:
        sys.exit(f"binary failed ({op}): {proc.stderr}")
    return proc.stdout.splitlines()


def main():
    binary = find_binary()
    corpus = build_corpus()
    stdin = "\n".join(corpus) + "\n"
    total = 0

    for op, ci in (("stem", False), ("stem-ci", True)):
        st = Cistem(ci)
        expected = [st.stem(w) for w in corpus]
        got = run(binary, op, stdin)
        m = 0
        for w, g, e in zip(corpus, got, expected):
            if g != e:
                m += 1
                if m <= 15:
                    print(f"  {op} {w!r}: nltk={e!r} rust={g!r}")
        print(f"{op}: {len(corpus)} words, {m} mismatches")
        total += m

    for op, ci in (("seg", False), ("seg-ci", True)):
        st = Cistem(ci)
        expected = [st.segment(w) for w in corpus]
        got = run(binary, op, stdin)
        m = 0
        for w, line, e in zip(corpus, got, expected):
            parts = line.split("\t")
            g = (parts[0], parts[1] if len(parts) > 1 else "")
            if g != e:
                m += 1
                if m <= 15:
                    print(f"  {op} {w!r}: nltk={e!r} rust={g!r}")
        print(f"{op}: {len(corpus)} words, {m} mismatches")
        total += m

    if total:
        sys.exit(1)
    print("ALL MATCH")


if __name__ == "__main__":
    main()
