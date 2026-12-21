// Kalk — your academic dashboard in the terminal.
// Copyright (C) 2026  yfloress
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as
// published by the Free Software Foundation, either version 3 of the
// License, or (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/agpl-3.0.html>.
//

//! Reading and writing the numbers typed in forms.
//!
//! A value that cannot be read is reported, never replaced by a default:
//! turning a mistyped grade into "no grade" loses it without a word.

use super::{App, InputField};
use crate::model::{MAX_GRADE, MIN_GRADE};

/// The text typed in a numeric field is not a number the field accepts.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct InvalidNumber;

/// Parse a decimal that may use a comma as its separator.
fn parse_decimal(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok()
}

/// Parse a 0-100 value; an empty field is a valid "nothing entered".
pub(super) fn parse_percent(text: &str) -> Result<Option<f64>, InvalidNumber> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    parse_decimal(text)
        .filter(|value| (MIN_GRADE..=MAX_GRADE).contains(value))
        .map(Some)
        .ok_or(InvalidNumber)
}

/// Parse a whole number; an empty field is a valid "nothing entered".
fn parse_count(text: &str) -> Result<Option<u32>, InvalidNumber> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    text.parse().map(Some).map_err(|_| InvalidNumber)
}

/// Format a grade for a form field: up to two decimals, and none for a whole
/// number ("40.1" stays, 55.0 becomes "55").
pub(super) fn format_grade(value: f64) -> String {
    if (value - value.round()).abs() < 1e-9 {
        format!("{value:.0}")
    } else {
        let text = format!("{value:.2}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl App {
    /// Read `text` as the 0-100 value of `field`. When it is not one, the form
    /// stays open with that field focused and says why.
    pub(super) fn read_percent(
        &mut self,
        field: InputField,
        text: &str,
    ) -> Result<Option<f64>, InvalidNumber> {
        parse_percent(text).inspect_err(|_| {
            self.reject_field(field, self.messages().percent_invalid);
        })
    }

    /// Same as [`Self::read_percent`], for fields that count things.
    pub(super) fn read_count(
        &mut self,
        field: InputField,
        text: &str,
    ) -> Result<Option<u32>, InvalidNumber> {
        parse_count(text).inspect_err(|_| {
            self.reject_field(field, self.messages().count_invalid);
        })
    }

    fn reject_field(&mut self, field: InputField, reason: &str) {
        self.input_field = field;
        self.set_warning(reason.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percents_accept_both_separators_and_an_empty_field() {
        assert_eq!(parse_percent("62.5"), Ok(Some(62.5)));
        assert_eq!(parse_percent(" 62,5 "), Ok(Some(62.5)));
        assert_eq!(parse_percent("0"), Ok(Some(0.0)));
        assert_eq!(parse_percent("100"), Ok(Some(100.0)));
        assert_eq!(parse_percent("  "), Ok(None));
    }

    #[test]
    fn unreadable_or_out_of_range_percents_are_rejected() {
        for text in ["6.2.", ".", "620", "-1", "NaN", "inf"] {
            assert_eq!(parse_percent(text), Err(InvalidNumber), "{text}");
        }
    }

    #[test]
    fn counts_are_whole_numbers() {
        assert_eq!(parse_count("12"), Ok(Some(12)));
        assert_eq!(parse_count(""), Ok(None));
        assert_eq!(parse_count("1.5"), Err(InvalidNumber));
    }

    #[test]
    fn grades_are_written_without_trailing_zeros() {
        assert_eq!(format_grade(55.0), "55");
        assert_eq!(format_grade(40.1), "40.1");
        assert_eq!(format_grade(33.333), "33.33");
    }
}
