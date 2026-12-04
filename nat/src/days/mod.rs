// Module declarations for each day's solution.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::error::Error;

// Modules containing the implementations for each day's challenge.
//
// These are not public to ensure that the find(...) function is used to access
// `Day` implementations.
mod day01;

/// A struct representing the solution to a day's challenge, containing answers
/// for both parts.
pub struct Solution {
    /// The answer to part 1 of the challenge.
    pub part1: String,
    /// The answer to part 2 of the challenge.
    pub part2: String,
}

/// A trait representing a day's challenge, which can be solved given an input.
///
/// Implementations of this trait must implement `Sync`, as this is required by
/// the inventory crate for collected types.
pub trait Day: Sync {
    /// Get the number of the day's challenge.
    ///
    /// # Returns
    ///
    /// The number of the day's challenge as an unsigned 8-bit integer.
    fn number(&self) -> u8;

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

/// A struct to wrap a `Day` implementation for registration with the inventory
/// crate, as the plugin registry requires concrete types.
///
/// This holds a reference to the `Day` implementation being registered.
pub struct DayRegistration(pub &'static dyn Day);

// Associate a plugin registry with the DayRegistration struct.
inventory::collect!(DayRegistration);

/// Find the registered implementation for a given day number.
///
/// # Arguments
///
/// * `number` - The number of the day's challenge to find.
///
/// # Returns
///
/// A `Result` containing a reference to the registered `Day` implementation if
/// found, or an error if no implementation is registered or if multiple
/// implementations exist.
pub fn find(number: u8) -> Result<&'static dyn Day, Box<dyn Error>> {
    // Iterate over the inventory of registered day implementations, filtering
    // to get only those that match the requested day number.
    let mut matching = inventory::iter::<DayRegistration>
        .into_iter()
        .filter(|registration| registration.0.number() == number);

    // At this point, `matching` is an iterator over all registrations that
    // match the requested day number. Get the first matching registration, or
    // return an error if no matching registration is found.
    let day = matching
        .next()
        .ok_or_else(|| format!("No implementations registered for day: {number}"))?;

    // At this point, `day` is the first matching registration. Check if there
    // are any additional matches, which would indicate duplicate registrations.
    if matching.next().is_some() {
        // If there is an additional match, return an error indicating duplicate
        // registrations.
        return Err(format!("Multiple implementations registered for day: {number}").into());
    }

    // Return the matching Day implementation, which is the only implementation
    // for the requested day number.
    Ok(day.0)
}
