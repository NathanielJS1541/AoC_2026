// Module declarations for each day's solution.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

pub mod day01;

use std::error::Error;

/// A struct representing the solution to a day's challenge, containing answers
/// for both parts.
pub struct Solution {
    /// The answer to part 1 of the challenge.
    pub part1: String,
    /// The answer to part 2 of the challenge.
    pub part2: String,
}

/// A trait representing a day's challenge, which can be solved given an input.
pub trait Day {
    /// Solve the day's challenge using the provided input string.
    ///
    /// # Arguments
    ///
    /// * `input` - A string slice containing the input data for the challenge.
    ///
    /// # Returns
    ///
    /// A `Result` containing the `Solution` if successful, or an error if the
    /// input is invalid or the solution cannot be computed.
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>>;
}
