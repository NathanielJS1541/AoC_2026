// Input handling.
//
// Copyright (C) 2026 Nathaniel Struselis
// SPDX-License-Identifier: AGPL-3.0-only
// See LICENSE in the project root for the full license text.

use std::{fs, io, path::Path};

/// Loads the contents of a file into a string.
///
/// # Arguments
///
/// * `path` - A reference to the path of the file to be read.
///
/// # Returns
///
/// An `io::Result` containing the file contents as a `String` if successful, or
/// an error if the file could not be read.
pub fn load(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}
