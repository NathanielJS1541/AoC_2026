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

/// Represents a fancy microwave button with a specific function and optional
/// operands.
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
    /// * `left_operand` - The left operand for the button function, if
    ///   applicable.
    /// * `right_operand` - The right operand for the button function, if
    ///   applicable.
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
    /// * `Ok(())` if the button press was successful and the display was
    ///   updated.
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

#[cfg(test)]
mod tests {
    use super::{FancyMicrowave, FancyMicrowaveButton};

    /// Helper function to initialise the `FancyMicrowave` display to a known
    /// value and press a `FancyMicrowaveButton`, asserting the expected result.
    ///
    /// This constructs a new `FancyMicrowave` instance for each call to ensure
    /// no state is accidentally shared between tests.
    ///
    /// # Arguments
    ///
    /// * `button` - The `FancyMicrowaveButton` to press.
    /// * `initial_display` - The initial display value of the microwave.
    /// * `expected_display` - The expected display value after pressing the
    ///   button.
    ///
    /// # Errors
    ///
    /// Returns an error if pressing the button on the microwave fails.
    fn press_and_assert(
        button: &FancyMicrowaveButton,
        initial_display: u32,
        expected_display: u32,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // Ensure the microwave instance is not put into an invalid state.
        assert!(
            initial_display <= FancyMicrowave::MAX_DISPLAY_VALUE,
            "Initial display value cannot exceed {}",
            FancyMicrowave::MAX_DISPLAY_VALUE
        );

        // Create a new FancyMicrowave instance for each call, and set it to the
        // initial display value.
        let mut microwave = FancyMicrowave::new();
        microwave.display = initial_display;

        // Press the button. Any errors here should be propagated to the caller.
        microwave.press(button)?;

        // Assert that the resulting display value matches the expected value.
        assert_eq!(microwave.display, expected_display);

        Ok(())
    }

    #[test]
    fn button_append() -> Result<(), Box<dyn std::error::Error>> {
        // Create some append buttons with known values to test their behaviour,
        // ensuring each button correctly applies its value to the microwave
        // display.
        for button_value in 0..=9 {
            // Create the button corresponding to the current value.
            let button = FancyMicrowaveButton::parse(&format!("[{}]", button_value))?;

            // Test that the button correctly appends its value to the display
            // when the rest of the digits can be shifted to the left.
            //
            // `initial_display` is 95 to ensure the digit can be appended.
            press_and_assert(&button, 95, 950 + button_value)?;

            // Test that the button correctly appends its value when the display
            // is initially 0.
            press_and_assert(&button, 0, button_value)?;

            // Test that the button press does nothing when the digits cannot be
            // shifted to the left.
            press_and_assert(&button, 1234, 1234)?;
        }

        Ok(())
    }

    #[test]
    fn button_backspace() -> Result<(), Box<dyn std::error::Error>> {
        // Create a backspace button to test.
        let button_backspace = FancyMicrowaveButton::parse("[bksp]")?;

        // Test that the least significant digit from 4321 is removed correctly.
        press_and_assert(&button_backspace, 4321, 432)?;

        // Test that a single digit is removed correctly.
        press_and_assert(&button_backspace, 7, 0)?;

        // Test that the least significant digit from 19 is removed correctly.
        press_and_assert(&button_backspace, 19, 1)?;

        // Test that the least significant digit from 9621 is removed correctly.
        press_and_assert(&button_backspace, 9621, 962)?;

        // Test that pressing backspace on 0 leaves the display unchanged.
        press_and_assert(&button_backspace, 0, 0)?;

        Ok(())
    }

    #[test]
    fn button_divide() -> Result<(), Box<dyn std::error::Error>> {
        // Create some append buttons with known values to test their behaviour,
        // ensuring each button correctly applies its value to the microwave
        // display.
        //
        // Note: 0 is invalid for the division buttons as it would result in a
        // divide by zero error, so can't be parsed into a FancyMicrowaveButton.
        for button_value in 1..=9 {
            // Create the button corresponding to the current value.
            let button = FancyMicrowaveButton::parse(&format!("[/{}]", button_value))?;

            // Test that the button correctly divides the display value by its
            // value.
            press_and_assert(&button, 4873, 4873 / button_value)?;

            // Test that dividing 0 by any number results in 0.
            press_and_assert(&button, 0, 0)?;

            // Test that the division correctly tends towards 0.
            press_and_assert(&button, 1, 1 / button_value)?;
        }

        Ok(())
    }

    #[test]
    fn button_multiply() -> Result<(), Box<dyn std::error::Error>> {
        // Create some append buttons with known values to test their behaviour,
        // ensuring each button correctly applies its value to the microwave
        // display.
        for button_value in 0..=9 {
            // Create the button corresponding to the current value.
            let button = FancyMicrowaveButton::parse(&format!("[*{}]", button_value))?;

            // Test that the button multiplies various display values correctly.
            // Regardless of `button_value`, these should all leave the display
            // in range.
            press_and_assert(&button, 1, button_value)?;
            press_and_assert(&button, 9, 9 * button_value)?;
            press_and_assert(&button, 15, 15 * button_value)?;
            press_and_assert(&button, 76, 76 * button_value)?;
            press_and_assert(&button, 111, 111 * button_value)?;

            // Test that multiplying 0 by any number results in 0.
            press_and_assert(&button, 0, 0)?;

            // For large `button_value`s, test that the button press is ignored
            // if the multiplication would make the display go out of range.
            //
            // This can only be done when the result of the multiplication would
            // be larger than the original value.
            if button_value > 1 {
                press_and_assert(&button, 5612, 5612)?;
                press_and_assert(&button, 8531, 8531)?;
                press_and_assert(&button, 9999, 9999)?;
            }
        }

        Ok(())
    }

    #[test]
    fn button_oct() -> Result<(), Box<dyn std::error::Error>> {
        // Create an octal button to test.
        let button_oct = FancyMicrowaveButton::parse("[oct]")?;

        // Test various values that can be converted to octal correctly.
        press_and_assert(&button_oct, 7, 7)?;
        press_and_assert(&button_oct, 123, 173)?;
        press_and_assert(&button_oct, 981, 1725)?;
        press_and_assert(&button_oct, 3256, 6270)?;
        press_and_assert(&button_oct, 4095, 7777)?;

        // Test that 0 is correctly converted to an octal number.
        press_and_assert(&button_oct, 0, 0)?;

        // Test that the button press is ignored for values that cannot be
        // represented in 4 octal digits.
        press_and_assert(&button_oct, 4096, 4096)?;
        press_and_assert(&button_oct, 5000, 5000)?;
        press_and_assert(&button_oct, 6000, 6000)?;
        press_and_assert(&button_oct, 9999, 9999)?;

        Ok(())
    }

    #[test]
    fn button_replace() -> Result<(), Box<dyn std::error::Error>> {
        // Create some replace buttons to test.
        let button_0_to_5 = FancyMicrowaveButton::parse("[0->5]")?;
        let button_3_to_7 = FancyMicrowaveButton::parse("[3->7]")?;
        let button_6_to_2 = FancyMicrowaveButton::parse("[6->2]")?;
        let button_8_to_1 = FancyMicrowaveButton::parse("[8->1]")?;

        // Explicitly test replacing the initial 0, as this is directly
        // mentioned in the challenge.
        press_and_assert(&button_0_to_5, 0, 5)?;

        // Test various replacements that should succeed.
        press_and_assert(&button_0_to_5, 20, 25)?;
        press_and_assert(&button_0_to_5, 4030, 4535)?;
        press_and_assert(&button_3_to_7, 3, 7)?;
        press_and_assert(&button_3_to_7, 1332, 1772)?;
        press_and_assert(&button_6_to_2, 6, 2)?;
        press_and_assert(&button_6_to_2, 6616, 2212)?;
        press_and_assert(&button_8_to_1, 8, 1)?;
        press_and_assert(&button_8_to_1, 8128, 1121)?;

        // Test that replacements do not alter the display when the digit they
        // are supposed to replace is not present.
        press_and_assert(&button_0_to_5, 1234, 1234)?;
        press_and_assert(&button_3_to_7, 124, 124)?;
        press_and_assert(&button_6_to_2, 145, 145)?;
        press_and_assert(&button_8_to_1, 567, 567)?;

        Ok(())
    }

    #[test]
    fn initial_microwave_display() {
        // The challenge states that the microwave display should start at 0.
        let microwave = FancyMicrowave::new();
        assert_eq!(microwave.display, 0);
    }

    #[test]
    fn microwave_display_max_limit() {
        // Create some button strings that can increase the display value.
        let buttons = vec![
            "[1]",   // Append 1 to the display value.
            "[9]",   // Append 9 to the display value.
            "[*2]",  // Multiply the display value by 2.
            "[*9]",  // Multiply the display value by 9.
            "[oct]", // Convert the value to its octal representation.
        ];

        // Press each button and ensure that the display does not increase, as
        // the microwave display is limited to 4 characters.
        for button_string in buttons {
            // Try and parse the button string.
            let button = FancyMicrowaveButton::parse(button_string)
                .expect(&format!("Failed to parse button '{}'", button_string));

            // Try and press the button on a microwave set to the maximum
            // 4-digit display value (9999), asserting that the display value
            // did not increase, as the button presses should be skipped.
            let press_result = press_and_assert(&button, 9999, 9999);
            assert!(
                press_result.is_ok(),
                "Pressing button '{}' failed",
                button_string
            );
        }
    }

    #[test]
    fn microwave_display_min_limit() {
        // Create some button strings that can decrease the display value.
        let buttons = vec![
            "[/2]",   // Divide by 2.
            "[/9]",   // Divide by 9.
            "[bksp]", // Backspace.
        ];

        // Press each button and ensure that the display does not change.
        for button_string in buttons {
            // Try and parse the button string.
            let button = FancyMicrowaveButton::parse(button_string)
                .expect(&format!("Failed to parse button '{}'", button_string));

            // Try and press the button on a microwave with a display value of
            // 0, asserting that the display value doesn't change. The backing
            // type is a `u32`, so can't go negative, but test that the value
            // hasn't wrapped around into a large positive number.
            let press_result = press_and_assert(&button, 0, 0);
            assert!(
                press_result.is_ok(),
                "Pressing button '{}' failed",
                button_string
            );
        }
    }

    #[test]
    fn parse_multiple_digit_buttons() {
        // Create an array of multiple-digit button strings.
        let invalid_buttons = vec![
            "[12]", "[93]", "[00]", "[AB]", "[#!]", // Append.
            "[*24]", "[*95]", "[*XY]", "[*?!]", // Multiply.
            "[/36]", "[/97]", "[/00]", "[/CA]", "[//^]", // Divide.
            "[18->23]", "[92->85]", "[BE->EF]", "[::->;;]", // Replace.
        ];

        // The challenge input seems to imply that the numbers on the buttons
        // can only be single-digit numbers.
        //
        // Enforce this here, by asserting that all multi-digit buttons result
        // in an error.
        //
        // If this assumption is incorrect, both parse tests will have to be
        // combined to ensure that both single-digit and multi-digit buttons are
        // parsed successfully.
        for button_string in invalid_buttons {
            assert!(
                FancyMicrowaveButton::parse(button_string).is_err(),
                "Button '{}' did not return an error during parsing",
                button_string
            );
        }
    }

    #[test]
    fn parse_single_digit_buttons() {
        // Create an array of valid single-digit button strings.
        let valid_buttons = vec![
            "[1]", "[9]", // Append.
            "[*2]", "[*9]", // Multiply.
            "[/3]", "[/9]", // Divide.
            "[1->2]", "[9->8]", // Replace.
            "[oct]",  // Octal.
            "[bksp]", // Backspace.
        ];

        // Ensure that all valid buttons are parsed successfully.
        for button_string in valid_buttons {
            assert!(
                FancyMicrowaveButton::parse(button_string).is_ok(),
                "Button '{}' did not parse successfully",
                button_string
            );
        }

        // Create an array of invalid single-digit button strings.
        //
        // Note: A button that would divide by zero should be considered
        // invalid.
        let invalid_buttons = vec![
            "[]", // Empty button.
            "[A]", "[#]", // Append with invalid numbers.
            "[*C]", "[*@]", // Multiply with invalid numbers.
            "[/0]", "[/C]", "[/^]", // Divide with invalid numbers.
            "[A->F]", "[%->X]", // Replace with invalid numbers.
            "[junk]", "[bleep]", "(bloop)", // Invalid button patterns.
        ];

        // Ensure that all invalid buttons are parsed as errors.
        for button_string in invalid_buttons {
            assert!(
                FancyMicrowaveButton::parse(button_string).is_err(),
                "Button '{}' did not return an error during parsing",
                button_string
            );
        }
    }
}
