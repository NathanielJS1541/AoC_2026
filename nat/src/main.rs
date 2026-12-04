// Main package entry point.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use clap::Parser;

mod cli;
mod days;
mod input;

/// Entry point for the Advent of Code 2026 solutions.
///
/// # Returns
///
/// A `Result` indicating success or failure of the package execution.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command-line arguments.
    let options = cli::Options::parse();

    // Get a reference to an instance of the `Day` implementation for the
    // specified day. This will return an error if the day is not registered or
    // if there are duplicate implementations.
    let day = days::get_day(options.day)?;

    // Load the input file specified by the command-line arguments. This will
    // read the file into a string.
    let input = input::load(&options.input)?;

    // Solve the challenge for the specified day using the loaded input.
    let solution = day.solve(&input)?;

    // Print the computed answer to standard output.
    println!("Day {0:02} Solutions:", options.day);
    println!("Part 1: {}", solution.part1);
    println!("Part 2: {}", solution.part2);

    // Return success to indicate the program executed without errors.
    Ok(())
}
