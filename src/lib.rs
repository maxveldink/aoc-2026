use std::fs;
use std::path::PathBuf;

/// Returns the path to a day's input file (e.g. `inputs/day01.txt`).
pub fn input_path(day: u8) -> PathBuf {
    PathBuf::from("inputs").join(format!("day{day:02}.txt"))
}

/// Reads the puzzle input for `day`, normalizing CRLF line endings to LF.
/// Returns `Ok(None)` when the file does not exist or is still empty.
pub fn read_input(day: u8) -> std::io::Result<Option<String>> {
    let path = input_path(day);
    if !path.exists() {
        return Ok(None);
    }

    let raw = fs::read_to_string(path)?;
    let normalized = raw.replace("\r\n", "\n");
    if normalized.trim().is_empty() {
        return Ok(None);
    }

    Ok(Some(normalized))
}
