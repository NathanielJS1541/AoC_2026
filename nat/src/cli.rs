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
    /// The day of the Advent of Code challenge to solve. Since 2025, there have
    /// been 12 days of challenges each year.
    #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=12))]
    pub day: u8,

    /// The path to the input file for the specified day.
    #[arg(short, long, value_name = "PATH")]
    pub input: PathBuf,
}

// Unit tests for the command line argument parsing.
#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::{Parser, error::ErrorKind};

    use super::Options;

    /// The minimum valid day number for the Advent of Code challenge since
    /// 2025.
    const MIN_DAY: u8 = 1;
    /// The maximum valid day number for the Advent of Code challenge since
    /// 2025.
    const MAX_DAY: u8 = 12;

    /// Helper function to parse command-line options from given day and input
    /// arguments.
    ///
    /// # Arguments
    ///
    /// * `day_number` - An optional string representing the day number.
    /// * `input_path` - An optional string representing the path to the input
    ///   file.
    ///
    /// # Returns
    ///
    /// * `Ok(Options)` if the arguments are valid.
    /// * `Err(clap::Error)` if the arguments are invalid.
    fn parse_options_from_args(
        day_number: Option<&str>,
        input_path: Option<&str>,
    ) -> Result<Options, clap::Error> {
        // Construct the argument vector for parsing. The first element is the
        // program name.
        let mut args = vec!["test"];
        // If the day number is provided, add it to the argument vector.
        if let Some(day_number) = day_number {
            args.push("--day");
            args.push(day_number);
        }
        // If the input path is provided, add it to the argument vector.
        if let Some(input_path) = input_path {
            args.push("--input");
            args.push(input_path);
        }

        // Return the result of parsing the arguments.
        Options::try_parse_from(args)
    }

    #[test]
    fn invalid_cli_args_day_out_of_range() {
        // Test all day values outside the valid range (MIN_DAY..=MAX_DAY). All
        // of these should result in an error.
        for day in (0..=u8::MAX).filter(|day| !(MIN_DAY..=MAX_DAY).contains(day)) {
            let parse_result =
                parse_options_from_args(Some(&format!("{}", day)), Some("./input/day01.txt"));
            assert!(parse_result.is_err());
            assert_eq!(parse_result.unwrap_err().kind(), ErrorKind::ValueValidation);
        }
    }

    #[test]
    fn invalid_cli_args_invalid_format_day() {
        // Test supplying a malformed day argument. This should result in an
        // error.
        let parse_result = parse_options_from_args(Some("1.0"), Some("./input/day01.txt"));
        assert!(parse_result.is_err());
        assert_eq!(parse_result.unwrap_err().kind(), ErrorKind::ValueValidation);
    }

    #[test]
    fn invalid_cli_args_invalid_type_day() {
        // Test supplying an invalid type for the day argument. This should
        // result in an error.
        let parse_result = parse_options_from_args(Some("abc"), Some("./input/day01.txt"));
        assert!(parse_result.is_err());
        assert_eq!(parse_result.unwrap_err().kind(), ErrorKind::ValueValidation);
    }

    #[test]
    fn invalid_cli_args_missing_day() {
        // Test supplying no day argument. This should result in an error.
        let parse_result = parse_options_from_args(None, Some("./input/day01.txt"));
        assert!(parse_result.is_err());
        assert_eq!(
            parse_result.unwrap_err().kind(),
            ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn invalid_cli_args_missing_input() {
        // Test supplying no input argument. This should result in an error.
        let parse_result = parse_options_from_args(Some("1"), None);
        assert!(parse_result.is_err());
        assert_eq!(
            parse_result.unwrap_err().kind(),
            ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn valid_cli_args() {
        // Test supplying valid day and input arguments. This should be parsed
        // successfully.
        let parse_result = parse_options_from_args(Some("1"), Some("./input/day01.txt"));
        assert!(parse_result.is_ok());

        // Ensure that the parsed options match the supplied arguments.
        let options = parse_result.unwrap();
        assert_eq!(options.day, 1);
        assert_eq!(options.input, PathBuf::from("./input/day01.txt"));
    }

    #[test]
    fn valid_cli_args_in_range() {
        // Test all day values within the valid range (MIN_DAY..=MAX_DAY). All
        // of these should be parsed successfully.
        for day in MIN_DAY..=MAX_DAY {
            let day_string = day.to_string();
            let input_string = format!("./input/day{:02}.txt", day);
            let parse_result = parse_options_from_args(Some(&day_string), Some(&input_string));
            assert!(parse_result.is_ok());

            // Ensure that the parsed options match the supplied arguments.
            let options = parse_result.unwrap();
            assert_eq!(options.day, day);
            assert_eq!(options.input, PathBuf::from(&input_string));
        }
    }
}
