# Nat's Advent of Code 2026 Solutions

This year, I've decided to stick with a single language in the hopes of making
it _slightly_ closer to the end of the challenge. Turns out trying to learn a
new, and sometimes obscure, language every day makes the challenge much harder
than it already is... who would've thought?!

I'll be writing my solutions in [Rust](https://rust-lang.org/) to see what all
the fuss is about. My plan is to write a single Rust package that uses a command
line argument to select the day, and pass in the path to the input file.

## Build and Run

1. Install [`rustup`](https://rustup.rs/), which should give you access to a
   `rustc` compiler and the `cargo` command.
2. Navigate to `nat/` in a terminal.
3. Build and run the program, selecting a day and an input file:
   ```sh
   cargo run -- --day 1 --input path/to/input.txt # long form
   cargo run -- -d 1 -i path/to/input.txt # short form
   ```
