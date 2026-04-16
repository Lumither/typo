typo
====

Small CLI that takes a (possibly misspelled) word and prints the most likely
corrections, with per-character colored diff output.

Features:

* Damerau-Levenshtein matching over a BK-tree index
* Top-K suggestions, frequency-weighted — English dict is SCOWL ∩ wordfreq,
    ~87k words
* Per-grapheme ANSI coloring: green = match, red = substitute, yellow = insert,
    cyan = transpose
* On-disk cache for the BK-tree by default (~20ms warm startup);
    `--features embed-tree` bakes it into the binary (~30ms always)
* Stdin mode (one word per line)
* `Dictionary` / `TypoMatcher` traits — extensible to other word sources

Install
-------

    make install

Usage
-----

    $ typo recieve
    receive    d=1 zipf=4.85
    relieve    d=1 zipf=3.77
    believe    d=2 zipf=5.51
    received   d=2 zipf=5.16
    recipe     d=2 zipf=4.23

    typo -n 10 recieve
    echo "teh" | typo
    typo --color=never recieve

Build
-----

    make build         # cargo build --release
    make install       # cargo install --path . --bin typo --locked
    make clean         # cargo clean

    make data          # rebuild data/english.bin + data/english-tree.bin
    make refresh-data  # force refetch SCOWL + wordfreq, then rebuild
    make clean-data    # remove raw + built data

Dict data is committed, so the default build works offline.
`make refresh-data` requires `curl` and `uv` (for `wordfreq`).

License
-------

MIT
