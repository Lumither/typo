SCOWL_URL := http://app.aspell.net/create?max_size=60&spelling=US&max_variant=0&diacritic=both&download=wordlist&encoding=utf-8&format=inline

.PHONY: build install clean data refresh-data clean-raw clean-data

build:
	cargo build --release

install:
	cargo install --path . --bin typo --locked

clean:
	cargo clean

data: scripts/raw/scowl.txt scripts/raw/wordfreq-en.tsv
	cargo run --release --bin build-data

scripts/raw/scowl.txt:
	@mkdir -p $(@D)
	curl -sSL -o $@ "$(SCOWL_URL)"

scripts/raw/wordfreq-en.tsv: scripts/fetch-wordfreq.py
	@mkdir -p $(@D)
	uv run --with wordfreq --quiet python3 $< > $@

refresh-data: clean-raw data

clean-raw:
	rm -f scripts/raw/scowl.txt scripts/raw/wordfreq-en.tsv

clean-data: clean-raw
	rm -f data/english.bin data/english-tree.bin
