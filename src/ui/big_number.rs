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

//! Digits three rows tall, drawn with half blocks, for the one number on
//! screen that has to be read first.

use ratatui::text::Line;

/// Rows every digit takes.
pub(super) const BIG_ROWS: u16 = 3;

const DIGITS: [[&str; BIG_ROWS as usize]; 10] = [
    ["█▀█", "█ █", "▀▀▀"],
    ["▀█ ", " █ ", "▀▀▀"],
    ["▀▀█", "█▀▀", "▀▀▀"],
    ["▀▀█", " ▀█", "▀▀▀"],
    ["█ █", "▀▀█", "  ▀"],
    ["█▀▀", "▀▀█", "▀▀▀"],
    ["█▀▀", "█▀█", "▀▀▀"],
    ["▀▀█", "  █", "  ▀"],
    ["█▀█", "█▀█", "▀▀▀"],
    ["█▀█", "▀▀█", "▀▀▀"],
];

/// `number` in big digits, one line per row and one column between digits.
pub(super) fn big_number(number: u32) -> Vec<Line<'static>> {
    let digits: Vec<usize> = number
        .to_string()
        .bytes()
        .map(|b| usize::from(b - b'0'))
        .collect();
    (0..usize::from(BIG_ROWS))
        .map(|row| {
            let glyphs: Vec<&str> = digits.iter().map(|&d| DIGITS[d][row]).collect();
            Line::from(glyphs.join(" "))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_a_number_is_equally_wide() {
        for (number, width) in [(7, 3), (63, 7), (100, 11), (1_234_567_890, 39)] {
            let lines = big_number(number);
            assert_eq!(lines.len(), usize::from(BIG_ROWS));
            assert!(lines.iter().all(|line| line.width() == width), "{number}");
        }
    }
}
