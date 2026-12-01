// Main program entry point.
//
// SPDX-License-Identifier: AGPL-3.0-only.

use clap::Parser;

mod cli;
mod days;
mod input;

/// Entry point for the Advent of Code 2026 solutions.
///
/// # Returns
///
/// A `Result` indicating success or failure of the program execution.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse command-line arguments.
    let options = cli::Options::parse();

    // Load the input file specified by the command-line arguments. This will
    // read the file into a string.
    let input = input::load(&options.input)?;

    // Solve the challenge for the specified day using the loaded input.
    let answer = match options.day {
        1 => days::day01::solve(&input)?,
        _ => return Err(format!("Invalid day: {}", options.day).into()),
    };

    // Print the computed answer to standard output.
    println!("{answer}");

    // Return success to indicate the program executed without errors if it got
    // this far.
    Ok(())
}
