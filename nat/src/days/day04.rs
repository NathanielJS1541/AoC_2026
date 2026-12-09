// Day 04 solution for Advent of Code 2026.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::error::Error;

use super::{Day, RegisteredDay, Solution};

// Definition of the Day04 struct representing the solution for day 04.
struct Day04;

// Enter a RegisteredDay containing a reference to a Day04 instance into the
// plugin registry.
inventory::submit! {
    RegisteredDay {
        number: 4,
        instance: &Day04,
    }
}

// Implementation of the Day trait for Day04.
impl Day for Day04 {
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>> {
        // The logic in this challenge assumes that the barcode is ASCII, as it
        // operates on individual bytes as characters for performance. If the
        // input contains non-ASCII characters, return an error.
        if !input.is_ascii() {
            return Err("Day 04 input must contain only ASCII characters".into());
        }

        // Part 1: Calculate the minimum number of instructions needed to print
        // all of the barcodes in the input file, treating each line as a
        // separate barcode.
        let multiple_barcode_instructions = input
            .lines()
            .map(|barcode| get_barcode_print_instructions(barcode.as_bytes()))
            .sum::<usize>();

        // Part 2: Calculate the minimum number of instructions needed to print
        // the input file as a single barcode, removing any newline characters.
        let barcode = input.lines().flat_map(str::bytes).collect::<Vec<u8>>();
        let single_barcode_instructions = get_barcode_print_instructions(&barcode);

        // Return the Solution containing the computed answers for both parts.
        Ok(Solution {
            part1: multiple_barcode_instructions.to_string(),
            part2: single_barcode_instructions.to_string(),
        })
    }
}

/// Calculate the minimum number of instructions needed to print a barcode.
///
/// # Arguments
///
/// * `barcode` - A slice of bytes representing the barcode.
///
/// # Returns
///
/// The minimum number of instructions needed to print the barcode.
fn get_barcode_print_instructions(barcode: &[u8]) -> usize {
    // Iterate over the possible sizes of a repeating pattern in the barcode,
    // using brute force to check if a repeating pattern of that size can be
    // used to represent the entire barcode.
    //
    // The range of pattern sizes is from 1 to the length of the barcode
    // (exclusive), as the pattern of size equal to the barcode length will
    // always match so doesn't need to be brute-forced.
    //
    // Note: The printer is able to "partially" repeat a pattern, so the pattern
    // can have a length of barcode.len() - 1 and still be considered a
    // repeating pattern, which would save a single instruction.
    //
    // `instructions` will be set as soon as a pattern that can represent the
    // barcode is found.
    let mut instructions: Option<usize> = None;
    for pattern_size in 1..barcode.len() {
        // Check if a repeating pattern of the current size can represent the
        // entire barcode.
        if check_for_repeating_pattern(&barcode, pattern_size) {
            // Since the pattern size checks from smallest to largest, the first
            // successful match will yield the minimum number of instructions
            // needed to print the barcode. Store the pattern size and break.
            instructions = Some(pattern_size);
            break;
        }
    }

    // If no repeating pattern was found, the barcode must be entered in
    // entirety, using an instruction for each character.
    //
    // `unwrap_or_else` is used as a micro-optimization; lazily evaluating the
    // barcode length only if no repeating pattern is found. This is completely
    // pointless given the atrocity above, but it proves I am sometimes capable
    // of thought...
    instructions.unwrap_or_else(|| barcode.len())
}

/// Check if there is a repeating pattern of the given size that can be used to
/// represent the entire barcode.
///
/// # Arguments
///
/// * `barcode` - A reference to a slice of bytes representing the barcode.
/// * `pattern_size` - The size of the repeating pattern to check for.
///
/// # Returns
///
/// `true` if a repeating pattern of the given size can represent the entire
/// barcode, `false` otherwise.
fn check_for_repeating_pattern(barcode: &[u8], pattern_size: usize) -> bool {
    // The pattern must start at the beginning of the barcode and repeat every
    // `pattern_size` bytes to fully represent the barcode.
    //
    // Check each position in the pattern to ensure that all corresponding
    // bytes in the barcode match, ignoring '?' characters.
    //
    // pattern_valid will be set to `false` if any position in the pattern has
    // conflicting colours, and will remain `true` otherwise.
    let mut pattern_valid = true;
    for pattern_index in 0..pattern_size {
        // Get all colours that appear at this position in the pattern, when it
        // is repeated over the entire barcode slice.
        //
        // This is done by taking a slice of the barcode, starting with the
        // current pattern index, and then stepping by the pattern size to get
        // all bytes that should match this position in the pattern.
        //
        // Note that '?' characters are filtered out, since they match any
        // colour.
        let mut possible_colours = barcode[pattern_index..]
            .iter()
            .step_by(pattern_size)
            .filter(|&c| *c != b'?');

        // Check if any "real" colours exist at this position in the pattern, as
        // some pattern positions may consist entirely of '?' characters in the
        // barcode.
        if let Some(first_colour) = possible_colours.next() {
            // There is at least one colour at this position in the pattern.
            // Check whether the rest of the colours at this position match the
            // first colour.
            if !possible_colours.all(|c| c == first_colour) {
                // If there are multiple conflicting colours at this position,
                // the pattern is not valid. Break out of the loop early as
                // there is no need to check the rest of the pattern.
                pattern_valid = false;
                break;
            }
        } else {
            // No colour is found for this position, so the pattern is valid for
            // this position as any colour could be chosen to replace the '?'
            // characters.
        }
    }

    // Return whether the pattern is valid for the entire barcode.
    pattern_valid
}
