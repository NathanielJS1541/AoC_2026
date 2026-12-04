// Day 01 solution for Advent of Code 2026.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::collections::HashMap;
use std::error::Error;

use super::{Day, RegisteredDay, Solution};

// Definition of the Day01 struct representing the solution for day 01.
pub struct Day01;

// Enter a RegisteredDay containing a reference to a Day01 instance into the
// plugin registry.
inventory::submit! {
    RegisteredDay {
        number: 1,
        instance: &Day01,
    }
}

// Implementation of the Day trait for Day01.
impl Day for Day01 {
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>> {
        // Get the ID counts from the input, sorted by count in descending
        // order.
        let sorted_id_counts = get_sorted_id_counts(input);

        // Get the product of the 3 most common IDs for part 1.
        let part1 = sorted_id_counts
            .iter()
            .take(3)
            .map(|(id, _)| id.parse::<u32>())
            .product::<Result<u32, _>>()?;

        // Get the product of the 3 least common IDs for part 2.
        let part2 = sorted_id_counts
            .iter()
            .rev()
            .take(3)
            .map(|(id, _)| id.parse::<u32>())
            .product::<Result<u32, _>>()?;

        // Return the Solution containing the computed answers for both parts.
        Ok(Solution {
            part1: part1.to_string(),
            part2: part2.to_string(),
        })
    }
}

/// Get a sorted vector of IDs and the number of times they appeared in the
/// challenge input.
///
/// # Arguments
///
/// * `input` - A string slice containing the input for the challenge.
///
/// # Returns
///
/// A vector of `(ID, count)` pairs sorted by count in descending order. If two
/// IDs have the same count, the IDs are sorted in ascending alphabetical order.
fn get_sorted_id_counts(input: &str) -> Vec<(String, u32)> {
    // Count the occurrences of each ID into a HashMap, using the ID as the key.
    let mut id_counts: HashMap<String, u32> = HashMap::new();
    for line in input.lines() {
        *id_counts.entry(line.to_string()).or_insert(0) += 1;
    }

    // Convert the HashMap into a vector of (ID, count) pairs for sorting.
    let mut sorted_id_counts = id_counts.into_iter().collect::<Vec<_>>();

    // Sort the vector by count in descending order, breaking ties by ID in
    // ascending alphabetical order.
    sorted_id_counts.sort_by(|(left_id, left_count), (right_id, right_count)| {
        right_count
            .cmp(left_count)
            .then_with(|| left_id.cmp(right_id))
    });

    // Return the sorted vector of (ID, count) pairs.
    sorted_id_counts
}
