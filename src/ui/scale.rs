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

//! Bars on the 0-100 scale: how far a grade is, where passing starts, and how
//! far the course can still get.

use ratatui::{
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use super::theme::theme;
use crate::model::MAX_GRADE;

/// The characters a bar is made of. Its parts differ in shape and not only in
/// colour, so it also reads without colour.
#[derive(Debug, Clone, Copy)]
pub(super) struct Strokes {
    earned: &'static str,
    reachable: &'static str,
    beyond: &'static str,
    goal: &'static str,
}

/// For whole courses.
pub(super) const BLOCK: Strokes = Strokes {
    earned: "\u{2588}",
    reachable: "\u{2592}",
    beyond: "\u{2591}",
    goal: "\u{2503}",
};

/// For single evaluations, lighter so that a list of them stays quiet.
pub(super) const THIN: Strokes = Strokes {
    earned: "\u{2501}",
    reachable: "\u{2504}",
    beyond: "\u{2504}",
    goal: "\u{253f}",
};

/// A bar `width` cells wide: filled up to `grade`, shaded up to `ceiling`, and
/// marked where `goal` is.
pub(super) fn scale(
    grade: f64,
    goal: f64,
    ceiling: f64,
    color: Color,
    strokes: Strokes,
    width: usize,
) -> Line<'static> {
    let t = theme();
    let goal_at = cell_at(goal, width).min(width.saturating_sub(1));
    // The goal is a cell of its own, so a grade short of it never covers it.
    let earned = if grade < goal {
        cell_at(grade, width).min(goal_at)
    } else {
        cell_at(grade, width)
    };
    let reachable = cell_at(ceiling, width).max(earned);

    (0..width)
        .map(|cell| {
            let plain = |symbol, color| Span::styled(symbol, Style::default().fg(color));
            if cell == goal_at {
                Span::styled(
                    strokes.goal,
                    Style::default()
                        .fg(t.text_primary)
                        .add_modifier(Modifier::BOLD),
                )
            } else if cell < earned {
                plain(strokes.earned, color)
            } else if cell < reachable {
                plain(strokes.reachable, t.text_secondary)
            } else {
                plain(strokes.beyond, t.text_muted)
            }
        })
        .collect()
}

/// Replace the cell where `grade` falls with a `◇` to aim at.
pub(super) fn mark_target(bar: &mut Line<'static>, grade: f64, color: Color) {
    let width = bar.spans.len();
    if width > 0 {
        bar.spans[cell_at(grade, width).min(width - 1)] = Span::styled(
            "\u{25c7}",
            Style::default().fg(color).add_modifier(Modifier::BOLD),
        );
    }
}

fn cell_at(grade: f64, width: usize) -> usize {
    let cells = grade.clamp(0.0, MAX_GRADE) / MAX_GRADE * width as f64;
    (cells.round() as usize).min(width)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(grade: f64, goal: f64, ceiling: f64, width: usize) -> String {
        text(&scale(grade, goal, ceiling, Color::Reset, BLOCK, width))
    }

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    #[test]
    fn it_places_grade_goal_and_ceiling() {
        assert_eq!(bar(30.0, 60.0, 80.0, 10), "███▒▒▒┃▒░░");
        assert_eq!(bar(80.0, 60.0, 100.0, 10), "██████┃█▒▒");
    }

    #[test]
    fn it_always_fills_its_width_and_shows_the_goal() {
        for width in 1..=60 {
            for grade in [0.0, 54.4, 55.0, 100.0] {
                for goal in [0.0, 55.0, 100.0] {
                    let bar = bar(grade, goal, 100.0, width);
                    assert_eq!(bar.chars().count(), width);
                    assert_eq!(bar.matches(BLOCK.goal).count(), 1, "{bar}");
                }
            }
        }
        assert_eq!(bar(50.0, 55.0, 100.0, 0), "");
    }

    #[test]
    fn a_grade_just_short_of_the_goal_does_not_reach_past_it() {
        assert!(!bar(54.0, 55.0, 54.0, 10).ends_with(BLOCK.earned));
    }

    #[test]
    fn a_target_takes_the_cell_of_its_grade() {
        let mut line = scale(0.0, 55.0, 0.0, Color::Reset, THIN, 10);
        mark_target(&mut line, 70.0, Color::Reset);
        assert_eq!(text(&line), "┄┄┄┄┄┄┿◇┄┄");
        mark_target(&mut Line::default(), 70.0, Color::Reset);
    }
}
