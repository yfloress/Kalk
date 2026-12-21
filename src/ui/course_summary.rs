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

//! The block above the categories: what the course still takes to pass, and
//! where its grade can end up.
//!
//! The answer comes first and in big digits. Under it, when there is room, a
//! bar places the current grade, the goal and the ceiling on one scale.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Padding, Paragraph, Wrap},
};

use super::big_number::{BIG_ROWS, big_number};
use super::helpers::{fmt_grade, focused_border_style, format_weight_validation, truncate};
use super::owl::{OWL_WIDTH, draw_owl};
use super::theme::theme;
use super::transitions::Motion;
use crate::app::{App, Focus};
use crate::i18n::Messages;
use crate::model::{Course, Effort, MAX_GRADE, PathToPass, WeightValidation};

/// Column height from which the bar fits without crowding the categories.
const BAR_MIN_HEIGHT: u16 = 24;
/// Column width from which the big digits leave room for words beside them.
const DIGITS_MIN_WIDTH: u16 = 30;

/// Columns between the text and the owl.
const OWL_GAP: u16 = 2;

const FILLED: &str = "\u{2588}";
const REACHABLE: &str = "\u{2592}";
const BEYOND: &str = "\u{2591}";
const GOAL: &str = "\u{2503}";
const SEPARATOR: &str = " \u{b7} ";

/// Rows the summary takes out of a categories column of size `column`.
///
/// The needed grade stays big at every size; what a short terminal gives up
/// is the bar, whose figures are written out anyway.
pub(super) fn summary_height(column: Rect) -> u16 {
    // Borders, digits and figures; then the bar and the row that sets it apart.
    let rows = 2 + BIG_ROWS + 1;
    if has_bar(column) { rows + 2 } else { rows }
}

fn has_bar(column: Rect) -> bool {
    column.height >= BAR_MIN_HEIGHT
}

/// Draw the summary of `course` at the top of the categories column.
pub(super) fn draw_course_summary(
    frame: &mut Frame,
    app: &App,
    course: &Course,
    motion: &Motion,
    column: Rect,
) {
    let m = app.messages();
    let area = Rect {
        height: summary_height(column).min(column.height),
        ..column
    };
    let path = course.path_to_pass();
    let color = path_color(&path);

    let block = Block::default()
        .title(format!(" {} ", course.name))
        .borders(Borders::ALL)
        .border_type(theme().border_type)
        .border_style(focused_border_style(app.focus == Focus::Categories))
        .padding(Padding::horizontal(1));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let answer = Answer::new(course, &path, m);
    let details = detail_segments(course, &path, m);
    let scale_rows = if has_bar(column) { 2 } else { 1 };
    let rows = Layout::vertical([Constraint::Min(0), Constraint::Length(scale_rows)]).split(inner);

    if column.width >= DIGITS_MIN_WIDTH {
        // With nothing left to ask for, the grade itself is the news.
        let number = answer.number.or(motion
            .grade
            .or(course.final_grade())
            .map(Course::round_grade));
        let mut text_area = draw_number(frame, number, color, rows[0]);

        let caption = Line::styled(answer.caption(), bold(color));
        let note = note(course, &path, m);
        let needed = caption.width().max(note.as_ref().map_or(0, Span::width)) as u16;
        if text_area.width >= needed + OWL_GAP + OWL_WIDTH {
            draw_owl(frame, course, &path, color, motion.hopping, rows[0]);
            text_area.width -= OWL_GAP + OWL_WIDTH;
        }

        // In a narrow column the caption takes a second line, and the last
        // ones give way to it.
        let mut lines = vec![caption, joined(details, text_area.width.into())];
        lines.extend(note.map(|note| joined(vec![note], text_area.width.into())));
        text_area.height = text_area.height.min(BIG_ROWS);
        frame.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), text_area);
    } else {
        let headline = Line::styled(answer.sentence(), bold(color));
        let details = joined(details, inner.width.into());
        frame.render_widget(
            Paragraph::new(vec![headline, details]).wrap(Wrap { trim: true }),
            rows[0],
        );
    }

    draw_scale(frame, app, course, motion, color, rows[1]);
}

// =============================================================================
// The answer
// =============================================================================

/// The headline, split around its number so the number can be drawn big.
struct Answer {
    number: Option<f64>,
    before: String,
    after: String,
}

impl Answer {
    fn new(course: &Course, path: &PathToPass, m: &Messages) -> Self {
        let text = |before: &str| Self {
            number: None,
            before: before.to_string(),
            after: String::new(),
        };
        match path {
            PathToPass::NoEvaluations => text(m.no_grades_yet),
            PathToPass::Secured if course.next_ungraded().is_some() => text(m.path_secured),
            PathToPass::Secured => text(m.passed),
            PathToPass::Reachable { grade, open, .. } => Self {
                number: Some(grade.ceil()),
                before: m.need.to_string(),
                after: needed_scope(course, *open, m),
            },
            PathToPass::GlobalExam { grade: Some(grade) } => Self {
                number: Some(grade.ceil()),
                before: m.global_needed.to_string(),
                after: String::new(),
            },
            PathToPass::GlobalExam { grade: None } => text(m.need_grade_global_only),
            PathToPass::OutOfReach => text(m.cannot_pass),
        }
    }

    /// Everything on one line, number included.
    fn sentence(&self) -> String {
        let number = self.number.map(|n| format!("{n:.0}")).unwrap_or_default();
        self.words([&self.before, &number, &self.after])
    }

    /// The words alone, for when the number is drawn next to them.
    fn caption(&self) -> String {
        self.words([&self.before, "", &self.after])
    }

    fn words(&self, parts: [&str; 3]) -> String {
        parts
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(" ")
    }
}

/// Which evaluations the needed grade is about: "in C3" when a single one is
/// left, "in each pending one" otherwise.
pub(super) fn needed_scope(course: &Course, open: usize, m: &Messages) -> String {
    course
        .next_ungraded()
        .filter(|_| open == 1)
        .and_then(|(ci, ei)| course.categories.get(ci)?.evaluations.get(ei))
        .map(|evaluation| format!("{} {}", m.metric_in, evaluation.name))
        .unwrap_or_else(|| m.metric_in_each_open.to_string())
}

/// Draw `number` in big digits at the left of `area` and return what is left
/// of it for the text.
fn draw_number(frame: &mut Frame, number: Option<f64>, color: Color, area: Rect) -> Rect {
    let digits = number.map(|n| big_number(n as u32)).unwrap_or_default();
    let digits_width = digits.first().map_or(0, |row| row.width() as u16 + 3);
    let columns =
        Layout::horizontal([Constraint::Length(digits_width), Constraint::Min(0)]).split(area);
    frame.render_widget(
        Paragraph::new(digits).style(Style::default().fg(color)),
        columns[0],
    );
    columns[1]
}

/// What is still open, preceded by anything that makes the numbers wrong.
fn detail_segments(course: &Course, path: &PathToPass, m: &Messages) -> Vec<Span<'static>> {
    let t = theme();
    let muted = Style::default().fg(t.text_muted);
    let mut segments = Vec::new();

    let weights = course.validate_weights();
    let weights_color = match weights {
        WeightValidation::Valid | WeightValidation::Empty => None,
        WeightValidation::Under(_) => Some(t.status_warn),
        WeightValidation::Over(_) => Some(t.status_fail),
    };
    if let Some(color) = weights_color {
        segments.push(Span::styled(
            format!(
                "{} {}",
                m.header_weights,
                format_weight_validation(&weights, m)
            ),
            Style::default().fg(color),
        ));
    }

    // A single one is already named in the headline.
    if let PathToPass::Reachable { open, .. } = path
        && *open > 1
    {
        segments.push(Span::styled(
            format!("{open} {}", m.metric_pending_word),
            muted,
        ));
    }
    if course.next_ungraded().is_some() {
        segments.push(Span::styled(
            format!("{} {:.0}%", m.metric_in_play, course.pending_weight()),
            muted,
        ));
    }
    if let Some(percent) = course
        .attendance
        .percent()
        .filter(|_| course.attendance.is_tracked())
    {
        let style = if course.attendance.is_below_requirement() {
            Style::default().fg(t.status_fail)
        } else {
            muted
        };
        segments.push(Span::styled(
            format!("{} {percent:.0}%", m.attendance_title),
            style,
        ));
    }
    segments
}

/// The rule that decides the grade when there is one, or how hard the needed
/// grade is to get.
fn note(course: &Course, path: &PathToPass, m: &Messages) -> Option<Span<'static>> {
    let result = course.compute_grade();
    let capped = result.failed_minimums.first().map(|f| &f.category_name);
    let limit = result
        .overridden_by
        .as_ref()
        .or(capped.filter(|_| *path == PathToPass::OutOfReach));
    if let Some(category) = limit {
        return Some(Span::styled(
            format!("{} {category}", m.grade_capped_by),
            Style::default().fg(theme().status_override),
        ));
    }
    let PathToPass::Reachable { effort, .. } = path else {
        return None;
    };
    let label = match effort {
        Effort::OnTrack => m.effort_on_track,
        Effort::Demanding => m.effort_demanding,
        Effort::Steep => m.effort_steep,
    };
    Some(Span::styled(
        label,
        Style::default().fg(theme().text_secondary),
    ))
}

fn path_color(path: &PathToPass) -> Color {
    let t = theme();
    match path {
        PathToPass::NoEvaluations => t.text_muted,
        PathToPass::Secured => t.status_pass,
        PathToPass::Reachable { effort, .. } => match effort {
            Effort::OnTrack => t.status_info,
            Effort::Demanding => t.status_warn,
            Effort::Steep => t.status_override,
        },
        PathToPass::GlobalExam { .. } => t.status_override,
        PathToPass::OutOfReach => t.status_fail,
    }
}

fn bold(color: Color) -> Style {
    Style::default().fg(color).add_modifier(Modifier::BOLD)
}

// =============================================================================
// The scale
// =============================================================================

/// The bar from 0 to 100, and under it the figures it is drawn from. With a
/// single row, only the figures.
fn draw_scale(
    frame: &mut Frame,
    app: &App,
    course: &Course,
    motion: &Motion,
    color: Color,
    area: Rect,
) {
    let (Some(grade), Some(ceiling)) = (course.final_grade(), course.best_case_grade()) else {
        return;
    };
    let shown = motion.grade.unwrap_or(grade);
    let width = usize::from(area.width);

    let figures = joined(scale_figures(app, course, motion, shown, ceiling), width);
    if area.height < 2 {
        frame.render_widget(figures, area);
        return;
    }

    let mut bar = scale_bar(shown, course.passing_grade, ceiling, width);
    for (span, color) in
        bar.spans
            .iter_mut()
            .zip([color, theme().text_secondary, theme().text_muted])
    {
        span.style = span.style.fg(color);
    }
    mark_goal(&mut bar, course.passing_grade, width);

    frame.render_widget(Paragraph::new(vec![bar, figures]), area);
}

/// Three runs of cells: earned, still reachable, and out of reach.
fn scale_bar(grade: f64, goal: f64, ceiling: f64, width: usize) -> Line<'static> {
    let earned = grade_cell(grade, width);
    // The goal is a cell of its own, so a grade short of it never covers it.
    let earned = if grade < goal {
        earned.min(goal_cell(goal, width))
    } else {
        earned
    };
    let reachable = grade_cell(ceiling, width).max(earned);
    Line::from(vec![
        Span::raw(FILLED.repeat(earned)),
        Span::raw(REACHABLE.repeat(reachable - earned)),
        Span::raw(BEYOND.repeat(width - reachable)),
    ])
}

/// Replace the cell where passing starts with a marker.
fn mark_goal(bar: &mut Line<'static>, goal: f64, width: usize) {
    let mut before = goal_cell(goal, width);
    for i in 0..bar.spans.len() {
        let cells = bar.spans[i].content.chars().count();
        if before < cells {
            let run = bar.spans.remove(i);
            let symbol: String = run.content.chars().take(1).collect();
            let marker = Span::styled(GOAL, bold(theme().text_primary));
            let split = [
                Span::styled(symbol.repeat(before), run.style),
                marker,
                Span::styled(symbol.repeat(cells - before - 1), run.style),
            ];
            bar.spans.splice(i..i, split);
            return;
        }
        before -= cells;
    }
}

fn grade_cell(grade: f64, width: usize) -> usize {
    let cells = grade.clamp(0.0, MAX_GRADE) / MAX_GRADE * width as f64;
    (cells.round() as usize).min(width)
}

fn goal_cell(goal: f64, width: usize) -> usize {
    grade_cell(goal, width).min(width.saturating_sub(1))
}

fn scale_figures(
    app: &App,
    course: &Course,
    motion: &Motion,
    shown: f64,
    ceiling: f64,
) -> Vec<Span<'static>> {
    let m = app.messages();
    let t = theme();
    let muted = Style::default().fg(t.text_muted);

    let mut segments = vec![Span::styled(
        format!(
            "{} {} \u{2192} {:.0}",
            m.current,
            fmt_grade(shown),
            Course::round_grade(shown)
        ),
        Style::default().fg(t.text_primary),
    )];

    let simulated = app
        .course_before_simulation()
        .and_then(Course::final_grade)
        .zip(course.final_grade())
        .map(|(before, now)| now - before);
    if let Some(gain) = motion.gain.or(simulated).filter(|g| g.abs() >= 0.05) {
        let color = if gain > 0.0 {
            t.status_pass
        } else {
            t.status_fail
        };
        segments.push(Span::styled(format!("{gain:+.1}"), bold(color)));
    }

    segments.push(Span::styled(
        format!("{} {:.0}", m.metric_goal, course.passing_grade),
        muted,
    ));
    segments.push(Span::styled(
        format!("{} {:.0}", m.metric_ceiling, Course::round_grade(ceiling)),
        muted,
    ));
    segments
}

/// Join `segments` with dots, dropping from the right whatever does not fit:
/// a missing figure is better than half of one.
fn joined(segments: Vec<Span<'static>>, width: usize) -> Line<'static> {
    let mut line = Line::default();
    for segment in segments {
        if line.spans.is_empty() {
            line.push_span(Span::styled(
                truncate(&segment.content, width),
                segment.style,
            ));
        } else if line.width() + SEPARATOR.chars().count() + segment.width() <= width {
            line.push_span(Span::styled(
                SEPARATOR,
                Style::default().fg(theme().text_muted),
            ));
            line.push_span(segment);
        } else {
            break;
        }
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(line: &Line) -> String {
        line.spans.iter().map(|s| s.content.as_ref()).collect()
    }

    fn marked(grade: f64, goal: f64, ceiling: f64, width: usize) -> String {
        let mut bar = scale_bar(grade, goal, ceiling, width);
        mark_goal(&mut bar, goal, width);
        text(&bar)
    }

    #[test]
    fn the_bar_places_grade_goal_and_ceiling() {
        assert_eq!(marked(30.0, 60.0, 80.0, 10), "███▒▒▒┃▒░░");
        assert_eq!(marked(80.0, 60.0, 100.0, 10), "██████┃█▒▒");
    }

    #[test]
    fn the_bar_always_fills_its_width_and_shows_the_goal() {
        for width in 1..=60 {
            for grade in [0.0, 54.4, 55.0, 100.0] {
                for goal in [0.0, 55.0, 100.0] {
                    let bar = marked(grade, goal, 100.0, width);
                    assert_eq!(bar.chars().count(), width);
                    assert_eq!(bar.matches(GOAL).count(), 1, "{bar}");
                }
            }
        }
        assert_eq!(marked(50.0, 55.0, 100.0, 0), "");
    }

    #[test]
    fn a_grade_just_short_of_the_goal_does_not_reach_past_it() {
        assert!(!marked(54.0, 55.0, 54.0, 10).ends_with(FILLED));
    }

    #[test]
    fn figures_that_do_not_fit_are_dropped_whole() {
        let segments = || vec![Span::raw("one"), Span::raw("two"), Span::raw("three")];
        assert_eq!(text(&joined(segments(), 40)), "one · two · three");
        assert_eq!(text(&joined(segments(), 12)), "one · two");
        assert_eq!(text(&joined(segments(), 2)), "o…");
    }
}
