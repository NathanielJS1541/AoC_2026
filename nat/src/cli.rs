// Command-line interface handling.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::path::PathBuf;

use clap::Parser;

/// Command-line options for the program.
#[derive(Debug, Parser)]
pub struct Options {
    /// The day of the Advent of Code challenge to solve.
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=1))]
    pub day: u8,

    /// The path to the input file for the specified day.
    #[arg(short, long, value_name = "PATH")]
    pub input: PathBuf,
}
