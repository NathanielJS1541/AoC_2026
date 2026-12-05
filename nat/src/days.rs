// Module declarations for each day's solution.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::{error::Error, fmt};

// Modules containing the implementations for each day's challenge.
//
// These are not public to ensure that the get_day(...) function is used to
// access `Day` implementation instances.
mod day01;

/// A struct representing the solution to a day's challenge, containing answers
/// for both parts.
pub struct Solution {
    /// The answer to part 1 of the challenge.
    pub part1: String,
    /// The answer to part 2 of the challenge.
    pub part2: String,
}

/// A trait representing the solution to a day's challenge, which can be used to
/// solve a given input.
///
/// Implementations of this trait must implement `Sync`, as this is required by
/// the inventory crate for collected types.
pub trait Day: Sync {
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

/// A day number and an instance of its associated `Day` implementation. This is
/// used to register each implementation with the inventory crate.
pub struct RegisteredDay {
    /// The number of the day implementation.
    pub number: u8,

    /// A reference to an instance of the `Day` implementation.
    pub instance: &'static dyn Day,
}

// Associate a plugin registry with the RegisteredDay struct.
inventory::collect!(RegisteredDay);

/// Errors that can occur while looking up a registered day.
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DayLookupError {
    /// No implementation is registered for the requested day number.
    NotFound { number: u8 },

    /// More than one implementation is registered for the requested day number.
    Duplicate { number: u8 },
}

/// Display implementation for the `DayLookupError` enum. This provides human-readable
/// error messages for each variant.
impl fmt::Display for DayLookupError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { number } => {
                write!(formatter, "No implementation registered for day: {number}")
            }
            Self::Duplicate { number } => {
                write!(
                    formatter,
                    "Multiple implementations registered for day: {number}"
                )
            }
        }
    }
}

// Error trait implementation for the `DayLookupError` enum. This allows it to
// be used as a standard error type in Rust.
impl Error for DayLookupError {}

/// Get an instance of the `Day` implementation for the specified day number.
///
/// # Arguments
///
/// * `number` - The number of the day implementation to get.
///
/// # Returns
///
/// A `Result` containing a reference to an instance of the `Day` implementation
/// for the specified day number, or a [`DayLookupError`] if no implementation
/// is registered or if multiple implementations exist for that number.
pub fn get_day(number: u8) -> Result<&'static dyn Day, DayLookupError> {
    // Find the RegisteredDays matching the requested day number.
    let mut matching_days = inventory::iter::<RegisteredDay>
        .into_iter()
        .filter(|registration| registration.number == number);

    // At this point, `matching_days` is an iterator over all RegisteredDays
    // that match the requested day number. Get the first RegisteredDay, or
    // return an error if no matching RegisteredDay is found.
    let day = matching_days
        .next()
        .ok_or(DayLookupError::NotFound { number })?;

    // At this point, `day` is the first matching RegisteredDay. If the iterator
    // yields another item, it indicates a duplicate implementation.
    if matching_days.next().is_some() {
        return Err(DayLookupError::Duplicate { number });
    }

    // Return the reference to the `Day` implementation instance.
    Ok(day.instance)
}
