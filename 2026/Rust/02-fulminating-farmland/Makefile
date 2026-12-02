YEAR=2026
DAY=2
APP=fulminating-farmland
SRC=$(APP).rs
SESSION=~/.aoc-session

all: run

run: input.txt $(APP)
	./$(APP)

test:
	rustc $(SRC) --test --edition=2024
	./$(APP)
	rm ./$(APP)

clean:
	rm -rf input.txt $(APP)

input.txt:
	@test -s $(SESSION) || { echo "Advent of Code session file not found ($(SESSION))."; exit 1; }
	curl --cookie "session=$$(cat $(SESSION))" "https://adventofcode.com/$(YEAR)/day/$(DAY)/input" -o $@

$(APP): $(SRC)
	rustc $(SRC) --edition=2024

.PHONY: all run test clean
