//! Current GNOME accelerators for the hotkey conflict warning (`lhs-tools conflicts`).

use std::io::{self, Read, Write};

use crate::gsettings_strv::pythonish_list;
use crate::logging;

/// Convert `gsettings list-recursively` text into conflict candidates.
///
/// # Parameters
/// - `listing`: lines of `schema key value`; values that are not string lists are skipped.
///
/// # Returns
/// One `schema key<TAB>accelerator` line per non-empty accelerator.
fn candidates(listing: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for line in listing.lines() {
        let mut parts = line.splitn(3, ' ');
        let (Some(schema), Some(key), Some(raw)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        for accel in pythonish_list(raw).unwrap_or_default() {
            if !accel.is_empty() {
                lines.push(format!("{schema} {key}\t{accel}"));
            }
        }
    }
    lines
}

/// Read a listing from stdin and print its conflict candidates.
///
/// # Returns
/// 0 on success, 1 when stdin or stdout fails.
pub fn run() -> i32 {
    let mut listing = Vec::new();
    let result = io::stdin().read_to_end(&mut listing).and_then(|_| {
        let mut out = io::stdout().lock();
        for line in candidates(&String::from_utf8_lossy(&listing)) {
            writeln!(out, "{line}")?;
        }
        out.flush()
    });
    match result {
        Ok(()) => 0,
        Err(error) => {
            logging::error(format!("conflicts failed: {error}"));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_only_set_accelerators_from_string_lists() {
        let listing = "s close ['<Alt>F4', '<Super>q']\ns none @as []\ns blank ['']\ns flag true\nbroken\n";
        assert_eq!(candidates(listing), ["s close\t<Alt>F4", "s close\t<Super>q"]);
    }
}
