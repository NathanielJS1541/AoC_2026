// Day 05 solution for Advent of Code 2026.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::{collections::HashSet, error::Error};

use regex::{Regex, regex};

use super::{Day, RegisteredDay, Solution};

// Definition of the Day05 struct representing the solution for day 05.
struct Day05;

// Enter a RegisteredDay containing a reference to a Day05 instance into the
// plugin registry.
inventory::submit! {
    RegisteredDay {
        number: 5,
        instance: &Day05,
    }
}

// Implementation of the Day trait for Day05.
impl Day for Day05 {
    fn solve(&self, input: &str) -> Result<Solution, Box<dyn Error>> {
        // Parse the input into FancyMicrowaveButton instances first. The input
        // is short but these buttons will be iterated over a lot, so it makes
        // sense to parse them into structured data first.
        let buttons = input
            .split_whitespace()
            .map(|button_string| FancyMicrowaveButton::parse(button_string))
            .collect::<Result<Vec<FancyMicrowaveButton>, Box<dyn Error>>>()?;

        // Part 1: Get the sum of all unique values it is possible to achieve
        // on the microwave with up to three button presses.
        let three_presses_values = get_possible_display_values(&buttons, Some(3))?
            .iter()
            .map(|v| *v as u64)
            .sum::<u64>()
            .to_string();

        // Part 2: Get the sum of all unique values it is possible to achieve
        // on the microwave with no limit on the number of button presses.
        let unlimited_presses_values = get_possible_display_values(&buttons, None)?
            .iter()
            .map(|v| *v as u64)
            .sum::<u64>()
            .to_string();

        // Return the Solution containing the computed answers for both parts.
        Ok(Solution {
            part1: three_presses_values,
            part2: unlimited_presses_values,
        })
    }
}

/// Represents the different functions a fancy microwave button can have.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum ButtonFunction {
    /// Appends the `right_operand` to the current display value, shifting the
    /// rest of the digits to the left.
    Append,
    /// Multiplies the current display value by the `right_operand`.
    Multiply,
    /// Divides the current display value by the `right_operand`.
    Divide,
    /// Replaces any occurrence of the `left_operand` in the current display
    /// value with the `right_operand`.
    Replace,
    /// Replaces the current display value with the digits of its octal
    /// representation.
    Octal,
    /// Removes the right-most digit from the current display value, shifting
    /// the rest of the digits to the right.
    Backspace,
}

/// Represents a fancy microwave button with a specific function and optional operands.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct FancyMicrowaveButton {
    /// The function that this button performs.
    function: ButtonFunction,
    /// The left operand for the button function, if applicable.
    ///
    /// If a `function` only requires one operand, it should be stored as the
    /// `right_operand` for consistency.
    left_operand: Option<u8>,
    /// The right operand for the button function, if applicable.
    ///
    /// If a `function` only requires one operand, it should be stored as the
    /// `right_operand` for consistency.
    right_operand: Option<u8>,
}

/// Implementation of methods for the `FancyMicrowaveButton` struct.
impl FancyMicrowaveButton {
    /// Creates a new `FancyMicrowaveButton` with the specified function and
    /// operands.
    ///
    /// # Arguments
    ///
    /// * `function` - The function that this button will perform.
    /// * `left_operand` - The left operand for the button function, if applicable.
    /// * `right_operand` - The right operand for the button function, if applicable.
    ///
    /// # Returns
    ///
    /// A new instance of `FancyMicrowaveButton` with the specified function and operands.
    fn new(function: ButtonFunction, left_operand: Option<u8>, right_operand: Option<u8>) -> Self {
        Self {
            function,
            left_operand,
            right_operand,
        }
    }

    /// Parses a string representation of a fancy microwave button and returns
    /// the corresponding `FancyMicrowaveButton` instance.
    ///
    /// # Arguments
    ///
    /// * `button_string` - The string representation of the button to parse.
    ///
    /// # Returns
    ///
    /// A `Result` containing the parsed `FancyMicrowaveButton` if successful,
    /// or an error if the string is invalid.
    fn parse(button_string: &str) -> Result<FancyMicrowaveButton, Box<dyn Error>> {
        // Define re-usable Regex instances for parsing different button types.
        //
        // Note: the challenge is not particularly clear about what a valid
        // "number" is on the buttons. The following assumptions are made here:
        // - The number on a button must be a single digit.
        // - Buttons should not contain an invalid number for their operation
        //   (i.e. no divide by 0).
        let append_regex: &Regex = regex!(r"^\[(?<number>\d)\]$");
        let multiply_regex: &Regex = regex!(r"^\[\*(?<number>\d)\]$");
        let divide_regex: &Regex = regex!(r"^\[\/(?<number>[1-9])\]$");
        let replace_regex: &Regex = regex!(r"^\[(?<left>\d)->(?<right>\d)\]$");

        // Attempt to parse the button_string into a FancyMicrowaveButton
        // instance.
        let button: Result<FancyMicrowaveButton, Box<dyn Error>>;
        if let Some(append_match) = append_regex.captures(button_string) {
            // The Append button matches `[X]`.
            button = Ok(FancyMicrowaveButton::new(
                ButtonFunction::Append,
                None,
                Some(append_match["number"].parse::<u8>()?),
            ));
        } else if let Some(multiply_match) = multiply_regex.captures(button_string) {
            // The Multiply button matches `[*X]`.
            button = Ok(FancyMicrowaveButton::new(
                ButtonFunction::Multiply,
                None,
                Some(multiply_match["number"].parse::<u8>()?),
            ));
        } else if let Some(divide_match) = divide_regex.captures(button_string) {
            // The Divide button matches `[/X]`.
            button = Ok(FancyMicrowaveButton::new(
                ButtonFunction::Divide,
                None,
                Some(divide_match["number"].parse::<u8>()?),
            ));
        } else if let Some(replace_match) = replace_regex.captures(button_string) {
            // The Replace button matches `[X->Y]`.
            button = Ok(FancyMicrowaveButton::new(
                ButtonFunction::Replace,
                Some(replace_match["left"].parse::<u8>()?),
                Some(replace_match["right"].parse::<u8>()?),
            ));
        } else if button_string == r"[oct]" {
            // The Octal button matches  exactly `[oct]`.
            button = Ok(FancyMicrowaveButton::new(ButtonFunction::Octal, None, None));
        } else if button_string == r"[bksp]" {
            // The Backspace button matches exactly `[bksp]`.
            button = Ok(FancyMicrowaveButton::new(
                ButtonFunction::Backspace,
                None,
                None,
            ));
        } else {
            // If none of the above patterns match, the button string is
            // invalid.
            button = Err(format!("Invalid button string: {}", button_string).into());
        }

        // Return the parsed button or an error if the string was invalid.
        button
    }
}

// A fancy microwave with a time display and various button functions.
struct FancyMicrowave {
    // The current value on the display of the microwave.
    //
    // This is limited to 4 digits and cannot be negative.
    //
    // Note: u32 is used here, even though the display is limited to 4 digits,
    // to ensure that intermediate calculations do not overflow.
    display: u32,
}

impl FancyMicrowave {
    // The maximum value that can be displayed on the microwave, which is
    // limited to 4 digits.
    const MAX_DISPLAY_VALUE: u32 = 9_999;

    // Create a new fancy microwave with the initial display showing 0.
    fn new() -> Self {
        Self { display: 0 }
    }

    /// Press a button on the microwave, updating the display accordingly.
    ///
    /// # Arguments
    ///
    /// * `button` - A reference to the `FancyMicrowaveButton` to be pressed.
    ///
    /// # Returns
    ///
    /// * `Ok(())` if the button press was successful and the display was updated.
    /// * `Err` if the button press was invalid or missing required operands.
    fn press(&mut self, button: &FancyMicrowaveButton) -> Result<(), Box<dyn Error>> {
        // Determine the new display value that should be shown on the microwave
        // based on the button that was pressed.
        let new_display: u32;
        match button.function {
            ButtonFunction::Append => {
                // Ensure required operands are present.
                if let Some(number) = button.right_operand {
                    // In base 10, appending a digit is equivalent to
                    // multiplying the current display value by 10 and adding
                    // the new digit.
                    new_display = self.display * 10 + number as u32;
                } else {
                    return Err("Append button missing right operand".into());
                }
            }
            ButtonFunction::Multiply => {
                // Ensure required operands are present.
                if let Some(number) = button.right_operand {
                    new_display = self.display * number as u32;
                } else {
                    return Err("Multiply button missing right operand".into());
                }
            }
            ButtonFunction::Divide => {
                // Ensure required operands are present.
                if let Some(number) = button.right_operand {
                    // Rust's default division for integers truncates towards
                    // zero, which for positive numbers is equivalent to floor
                    // division.
                    new_display = self.display / number as u32;
                } else {
                    return Err("Divide button missing right operand".into());
                }
            }
            ButtonFunction::Replace => {
                // Ensure required operands are present.
                if let (Some(left), Some(right)) = (button.left_operand, button.right_operand) {
                    // Convert the display value to a string to replace
                    // occurrences of the left operand with the right operand.
                    let time_str = self
                        .display
                        .to_string()
                        .replace(&left.to_string(), &right.to_string());

                    // Parse the modified time string back into a u32.
                    new_display = time_str.parse::<u32>()?;
                } else {
                    return Err("Replace button missing one or more operands".into());
                }
            }
            ButtonFunction::Octal => {
                // Convert the display value to its octal representation as a
                // then parse it back into a u32.
                new_display = format!("{:o}", self.display).parse::<u32>()?;
            }
            ButtonFunction::Backspace => {
                // In base 10, removing the last digit is equivalent to integer
                // division by 10.
                new_display = self.display / 10;
            }
        }

        // Ensure the new display value does not exceed the maximum. If it does,
        // the display will not be updated so the button press is "ignored".
        if new_display <= Self::MAX_DISPLAY_VALUE {
            self.display = new_display;
        }

        // Return Ok(()) to indicate the button press was handled successfully.
        Ok(())
    }
}

fn get_possible_display_values(
    buttons: &[FancyMicrowaveButton],
    max_presses: Option<usize>,
) -> Result<HashSet<u32>, Box<dyn Error>> {
    // Create a new instance of the microwave to simulate button presses.
    let mut microwave = FancyMicrowave::new();

    // Initialize the set of possible display values with the current microwave
    // time, as it can be achieved by pressing no buttons.
    let mut possible_display_values = HashSet::from([microwave.display]);

    // Generate all possible permutations of button presses until no new display
    // values were discovered in the last iteration, or the maximum number of
    // button presses has been reached (if specified).
    let mut button_presses = 0;
    let mut previous_values = vec![microwave.display];
    while !previous_values.is_empty() && max_presses.map_or(true, |max| button_presses < max) {
        // Record the newly discovered display values from pressing the next set
        // of buttons.
        let mut discovered_values = HashSet::new();

        // For all new values discovered in the previous iteration, try pressing
        // each button to see if a new display value is generated.
        for previous_display_value in previous_values {
            for button in buttons {
                // Restore the microwave to the previous display value before
                // pressing the next button.
                microwave.display = previous_display_value;

                // Press the button to change the display value.
                microwave.press(button)?;

                // Check if the resulting display value has been seen before,
                // adding it to the HashSet if it hasn't.
                if possible_display_values.insert(microwave.display) {
                    // Track the values that were discovered in this iteration.
                    discovered_values.insert(microwave.display);
                }
            }
        }

        // Store the new values discovered in this iteration for the next round
        // of button presses. Values that have been seen before won't be
        // included here, since all button combinations on them have already
        // been explored.
        previous_values = discovered_values.into_iter().collect();

        // Record the number of button presses completed so far.
        button_presses += 1;
    }

    // At this point, all possible display values have been discovered, either
    // because no new values were found in the last iteration or the maximum
    // number of button presses has been reached.
    Ok(possible_display_values)
}
