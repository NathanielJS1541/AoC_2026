// Day 03 solution for Advent of Code 2026.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::collections::HashSet;
use std::error::Error;

use super::{Day, RegisteredDay, Solution};

// Definition of the Day03 struct representing the solution for day 03.
struct Day03;

// Enter a RegisteredDay containing a reference to a Day03 instance into the
// plugin registry.
inventory::submit! {
    RegisteredDay {
        number: 3,
        instance: &Day03,
    }
}

// Implementation of the Day trait for Day03.
impl Day for Day03 {
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>> {
        // Parse the input into Tree instances containing the tree's coordinates
        // on the map grid.
        //
        // Note that a HashSet is used to store the Trees for efficient lookup.
        let map = parse_map(input);

        // Count the number of squares formed by trees on the map, including a
        // separate count of only squares aligned with the map axes.
        let (aligned_squares, total_squares) = count_tree_squares(&map);

        // Return the Solution containing the computed answers for both parts.
        Ok(Solution {
            // Part 1: The number of squares formed by trees that are aligned
            // with the map axes.
            part1: aligned_squares.to_string(),
            // Part 2: The total number of squares formed by trees, regardless
            // of alignment.
            part2: total_squares.to_string(),
        })
    }
}

/// A struct representing a tree on the map grid.
#[derive(Clone, Eq, Hash, PartialEq)]
struct Tree {
    /// The x-coordinate of the tree.
    x: i64,
    /// The y-coordinate of the tree.
    y: i64,
}

impl Tree {
    /// Creates a new Tree with the given x and y values.
    fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }
}

/// Counts the number of squares formed by Trees on the map grid.
///
/// Each pair of Trees is considered as a possible side of a square. Rotating
/// that side by 90 degrees and applying it to each tree in the pair gives the
/// positions of the other two Trees. A direction filter selects exactly one
/// side of each square, so each square is counted once even when it is rotated
/// relative to the map axes.
///
/// # Arguments
///
/// * `trees` - A reference to a `HashSet` containing all `Tree` instances on
///   the map.
///
/// # Returns
///
/// The number of axis-aligned squares and of all squares, respectively.
fn count_tree_squares(trees: &HashSet<Tree>) -> (usize, usize) {
    let mut aligned_squares = 0;
    let mut total_squares = 0;

    // HashSet iteration has no defined order. Create a Vec of Tree references
    // and then sort them by x then y, so each pair can be visited once with the
    // leftmost tree first. Trees in the same column have the same x; their y
    // order is just a tie-breaker.
    let mut ordered_trees: Vec<_> = trees.iter().collect();
    ordered_trees.sort_unstable_by_key(|tree| (tree.x, tree.y));

    // Iterate over each tree as the first corner of a potential square.
    for (index, tree1) in ordered_trees.iter().enumerate() {
        // For the second corner of the potential square, iterate over all trees
        // that come after tree1 in the sorted list. This considers each pair of
        // Trees exactly once, without checking a Tree against itself.
        //
        // Note that this is still pretty poorly optimised (O(n^2) lol), but
        // this reduces the number of iterations and it only needs to work once!
        for tree2 in &ordered_trees[index + 1..] {
            // The side vector points from tree1 to tree2. Because the list is
            // sorted by x, dx is never negative. Note that because I was lazy
            // parsing the input, the y-axis increases "down" the map.
            let dx = tree2.x - tree1.x;
            let dy = tree2.y - tree1.y;

            // Skip all but the side of the square that points "right" (positive
            // x direction) either in parallel to the "x-axis" or pointing "up"
            // (negative y direction).
            //
            // Each square has exactly one matching side, so this filter ensures
            // that each square is counted exactly once.
            if dx == 0 || dy > 0 {
                continue;
            }

            // Rotate the side vector 90 degrees ((dx, dy) to (-dy, dx)). Adding
            // this perpendicular vector to the coordinates of the Trees in the
            // pair gives the remaining two Trees that complete the square.
            let tree3 = Tree::new(tree1.x - dy, tree1.y + dx);
            let tree4 = Tree::new(tree2.x - dy, tree2.y + dx);

            // Trees must exist within the map at the predicted positions (tree3
            // and tree4) to form a valid square.
            if trees.contains(&tree3) && trees.contains(&tree4) {
                total_squares += 1;

                // If the vector from tree1 to tree2 is horizontal (dy == 0),
                // then the square is additionally aligned with the map axes.
                if dy == 0 {
                    aligned_squares += 1;
                }
            }
        }
    }

    (aligned_squares, total_squares)
}

/// Parses the input string into a set of Tree instances representing trees on
/// the map grid.
///
/// # Arguments
///
/// * `input` - A string slice representing the map, where '#' indicates tree
///   and '.' indicates empty space.
///
/// # Returns
///
/// A `HashSet` containing all `Tree` instances found on the map. Note that the
/// coordinates are based on the row and column positions in the input string,
/// so the x-coordinate increases left to right and the y-coordinate increases
/// top to bottom.
fn parse_map(input: &str) -> HashSet<Tree> {
    // Iterate over the lines in the input string, which represent the rows of
    // the map grid.
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            // Iterate over the characters in the line, which represent the
            // columns of the map grid.
            line.chars().enumerate().filter_map(move |(x, cell)| {
                // Check if the current cell contains a tree ('#').
                if cell == '#' {
                    // Create a new Tree instance with the map coordinates.
                    Some(Tree::new(x as i64, y as i64))
                } else {
                    // The current cell is empty, so return None.
                    None
                }
            })
        })
        .collect::<HashSet<Tree>>()
}
