# Nat's Advent of Code 2026 Solutions

To avoid the suffering that I've put myself through in
[previous](https://github.com/NathanielJS1541/AoC_2025)
[years](https://github.com/NathanielJS1541/AoC_2024), I've decided to stick with
a single language in the hopes of making it _slightly_ closer to the end of the
challenge. It turns out trying to learn a new, and sometimes obscure, language
every day makes the challenge much harder than it already is... who would've
thought?!

I'll be writing my solutions in [Rust](https://rust-lang.org/) to see what all
the fuss is about. My solutions are all implemented in a single Rust package
that uses command line arguments to select the day and pass in the path to the
input file. See the [usage information](#usage) to build and run the package, or
[Package Structure](#package-structure) for details about the decisions I've
made in this package.

<!-- omit from toc -->
## Contents
- [Usage](#usage)
  - [Requirements](#requirements)
  - [Build and Run](#build-and-run)
- [Package Structure](#package-structure)
  - [Adding a New Challenge Solution](#adding-a-new-challenge-solution)
- [Unit Tests](#unit-tests)

## Usage

### Requirements

This section assumes you have a `rustc` compiler and `cargo` installed. The
easiest way to install these is with [`rustup`](https://rustup.rs/).

### Build and Run

1. Navigate to the `nat/` directory in a terminal.
2. Build and run the package using `cargo`, selecting a day and an input file:
   ```sh
   cargo run -- --day 1 --input ./input/day01.txt # long form
   cargo run -- -d 1 -i ./input/day01.txt # short form
   ```

> [!NOTE]
> The `--` in the above commands is used to separate the arguments passed to
> the `cargo` command from those passed to the compiled package when run.

## Package Structure

Because all of my solutions are implemented in a single package, I wanted to
minimise the amount of churn when solving each day's challenge. To achieve this,
I’ve created a `Day` trait for each day’s solution to implement. The
[`inventory`](https://docs.rs/inventory/latest/inventory/index.html) crate
collects `RegisteredDay` values, each of which holds a reference to a `Day`
implementation along with the number of the day it represents. The registrations
can then be iterated over to find the implementation of any given day.

This allows each solution to be included in the main package with minimal
change to the surrounding source.

```text
AoC_2026                 # Repository root.
 └─ nat/
     ├─ src/
     │   ├─ days/        # Module of solutions to each day's challenge.
     │   │   ├─ dayXX.rs # Solution for a particular day's challenge.
     │   │   └─ mod.rs   # "days" module definitions.
     │   ├─ cli.rs       # Command line interface handling.
     │   ├─ input.rs     # Input file handling.
     │   └─ main.rs      # Main package entry point.
     ├─ .gitignore       # Rust .gitignore file.
     ├─ Cargo.lock       # Cargo dependency lockfile.
     ├─ Cargo.toml       # Cargo manifest for the project.
     └─ README.md        # You are here!
```

### Adding a New Challenge Solution

1. Add a new module under [`src/days/`](./src/days/) and declare it in
   `src/days.rs`. Note that the module should be private so that all
   implementations are accessed through the `days::get_day(...)` function.
2. Implement `Day` for the day's type in the new module.
3. Register a `RegisteredDay` with the day number and a reference to the
   implementation:
   ```rust
   inventory::submit! {
     RegisteredDay {
       number: 1,
       instance: &Day01,
     }
   }
   ```

A couple of points worth noting with this use of the `inventory` crate:
- The `Day` trait extends `Sync` so that `Day` implementations must be `Sync`
  because registered instances are shared.
- It is possible to register two `Day` implementations with the same number.
  When `days::get_day(...)` discovers a duplicate implementation for a given
  number, it will return an error.

## Unit Tests

Initially, I wrote a few unit tests for some shared modules because I wanted an
excuse to try writing unit tests in Rust. However, I found them particularly
useful for some of the "more involved" days; I could write tests for how I
wanted parsers or implementations to work, and keep track of my progress as I
wrote the code. I could also add unit tests for edge cases I spotted, and
ensure that I had properly fixed them.

You can run all the unit tests for the package with the following command from
the `nat/` directory:
```sh
cargo test
```
