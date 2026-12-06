// Day 02 solution for Advent of Code 2026.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::collections::HashMap;
use std::error::Error;

use super::{Day, RegisteredDay, Solution};

// Definition of the Day02 struct representing the solution for day 02.
struct Day02;

// Enter a RegisteredDay containing a reference to a Day02 instance into the
// plugin registry.
inventory::submit! {
    RegisteredDay {
        number: 2,
        instance: &Day02,
    }
}

// Implementation of the Day trait for Day02.
impl Day for Day02 {
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>> {
        // Parse the input into individual instruction characters, trimming the
        // trailing whitespace from the input as it will not be a valid
        // instruction character.
        let instructions = input.trim_end().chars();

        // Create a Waypoints instance to track the current program position.
        let mut waypoints = Waypoints::new();

        // Part 1: Follow the instructions in the program to calculate the
        // distance it would cause the robot to travel.
        let mut program_distance: usize = 0;
        for instruction in instructions.clone() {
            program_distance += waypoints.move_to(instruction)?;
        }

        // Get the counts of each instruction character for part 2.
        let mut instruction_counts = HashMap::new();
        for instruction in instructions {
            *instruction_counts.entry(instruction).or_insert(0) += 1;
        }

        // Reset the waypoints to the starting position for part 2.
        waypoints.reset();

        // Part 2: Calculate the longest possible distance the robot could
        // travel by re-arranging the instructions in the existing program:
        // - Instructions are grouped together as the largest distance (6) is
        //   achieved when travelling repeatedly to the same waypoint.
        // - The instruction groups are arranged r -> v -> b -> g -> y -> o to
        //   maximise the distance travelled when changing between groups (5
        //   max). This ordering comes from instructing the robot to go to the
        //   waypoint just before the one it is currently on in the repeating
        //   sequence.
        // - Empty groups are skipped, which will reduce the distance travelled
        //   to the next group in the sequence.
        let mut longest_distance: usize = 0;
        for instruction in ['r', 'v', 'b', 'g', 'y', 'o'] {
            // Skip empty instruction groups.
            if let Some(&count) = instruction_counts.get(&instruction) {
                // Calculate the distance between the previous group and the
                // current group.
                longest_distance += waypoints.move_to(instruction)?;
                // Calculate the distance for the remaining instructions in the
                // group.
                longest_distance += Waypoints::WAYPOINT_PATTERN_SIZE * (count - 1);
            }
        }

        // Return the Solution containing the computed answers for both parts.
        Ok(Solution {
            part1: program_distance.to_string(),
            part2: longest_distance.to_string(),
        })
    }
}

/// A struct representing the waypoints that the robot travels over. It keeps
/// track of the current position in the repeating waypoint pattern.
struct Waypoints {
    /// The current index in the waypoint pattern.
    index: usize,
}

impl Waypoints {
    /// The number of waypoints in the repeating pattern that the robot travels
    /// over.
    const WAYPOINT_PATTERN_SIZE: usize = 6;

    /// Create a new Waypoints instance starting at the first waypoint.
    ///
    /// # Returns
    ///
    /// A new Waypoints instance with the index set to the first waypoint.
    fn new() -> Self {
        Self { index: 0 }
    }

    /// Get the index of the given instruction in the repeating waypoint
    /// pattern.
    ///
    /// # Arguments
    ///
    /// * `instruction` - The instruction whose index is to be found.
    ///
    /// # Returns
    ///
    /// The index of the instruction in the repeating waypoint pattern, or an
    /// error if the instruction is invalid.
    fn get_index(instruction: char) -> Result<usize, Box<dyn Error>> {
        match instruction {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => Err(format!(
                "Invalid instruction: {:?}; Expected one of 'r', 'o', 'y', 'g', 'b', 'v'",
                instruction
            )
            .into()),
        }
    }

    /// Move to the given instruction and return the distance travelled. Note
    /// that moving to the same waypoint that the robot is currently at will
    /// cause the robot to move a full cycle through the waypoint pattern.
    ///
    /// # Arguments
    ///
    /// * `instruction` - The instruction to move to.
    ///
    /// # Returns
    ///
    /// The distance travelled to reach the instruction, or an error if the
    /// instruction is invalid.
    fn move_to(&mut self, instruction: char) -> Result<usize, Box<dyn Error>> {
        let instruction_index = Waypoints::get_index(instruction)?;

        // Calculate the distance from the current index to the instruction
        // index.
        let distance = if instruction_index > self.index {
            // The instruction is ahead of the current index in the pattern,
            // simply calculate the difference between the indexes.
            instruction_index - self.index
        } else {
            // The instruction is behind the current index in the pattern, so
            // add the pattern length to the instruction index to "wrap around"
            // the end of the pattern.
            //
            // This also ensures that we can use unsigned arithmetic without
            // underflow.
            (Self::WAYPOINT_PATTERN_SIZE + instruction_index) - self.index
        };

        // Update the current index to the instruction index.
        self.index = instruction_index;

        // Return the distance travelled to reach the instruction.
        Ok(distance)
    }

    /// Reset the waypoint index to the first waypoint.
    fn reset(&mut self) {
        self.index = 0;
    }
}
