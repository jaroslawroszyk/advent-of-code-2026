# advent-of-code-2026

Rust solutions to Advent of Code 2026.

## Layout

```text
assets/examples/dayXX.txt   example input from the puzzle text
assets/inputs/dayXX.txt     puzzle input (gitignored)
src/advent/dayXX.rs         solution for day XX
src/puzzle.rs               Puzzle trait and day dispatch
src/assets.rs               input loaders
src/macros.rs               parsing and collection helpers
tests/advent_tests.rs       expected answers for the examples
```

## Usage

```sh
cargo build
cargo run --release -- 1
cargo test
cargo test day01
```
