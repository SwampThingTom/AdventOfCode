YEAR=2026
DAY=5
SESSION=~/.aoc-session

all: run

build:
	cargo build

run: input.txt
	cargo run

test:
	cargo test

clean:
	cargo clean
	rm -f input.txt RhythmicFactory

input.txt:
	@test -s $(SESSION) || { echo "Advent of Code session file not found ($(SESSION))."; exit 1; }
	curl --cookie "session=$$(cat $(SESSION))" "https://adventofcode.com/$(YEAR)/day/$(DAY)/input" -o $@

.PHONY: all build run test clean
