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

//! The course panel: the summary on top, and under it every category followed
//! by its evaluations, so the whole course reads without moving.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};

use super::course_summary::{MAX_WIDTH, draw_course_summary, summary_height};
use super::empty_state::draw_empty_state;
use super::helpers::{draw_scrollbar, focused_border_style, truncate};
use super::icons::{IconSet, icons};
use super::keyhints::styled_keybindings;
use super::scale::{THIN, mark_target, scale};
use super::theme::theme;
use super::transitions::Motion;
use crate::app::{App, DetailRow, Focus};
use crate::i18n::Messages;
use crate::model::{
    Course, CourseGradeResult, EvalViolation, FailedMinimum, GlobalExamPolicy, PathToPass, Pending,
    Plan,
};

/// Room before an evaluation's name, where the cursor goes.
const INDENT: usize = 3;
/// Columns a grade takes: "100.0", or "72" with its decimals left blank.
const GRADE_WIDTH: usize = 6;
const NAME_MAX: usize = 36;
const BAR_WIDTH: std::ops::RangeInclusive<usize> = 10..=28;

/// The part of the course panel the summary takes.
pub(super) fn summary_rect(panel: Rect) -> Rect {
    let inner = panel.inner(Margin::new(1, 1));
    Rect {
        height: summary_height(inner).min(inner.height),
        ..inner
    }
}

pub(super) fn draw_course_detail(
    frame: &mut Frame,
    app: &App,
    course: &Course,
    motion: &Motion,
    area: Rect,
) {
    let m = app.messages();
    let t = theme();
    let border_style = focused_border_style(app.focus != Focus::Courses);
    let mut block = Block::default()
        .title(format!(" {} ", course.name))
        .borders(Borders::ALL)
        .border_type(t.border_type)
        .border_style(border_style);
    // What `p` would paste, so nobody has to remember it.
    if let Some((name, _, _)) = &app.clipboard_evaluation {
        block = block.title_bottom(format!(" {}: {} ", m.yank, truncate(name, 18)));
    }
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let summary = summary_rect(area);
    draw_course_summary(frame, app, course, motion, summary.inner(Margin::new(1, 0)));

    let [_, divider, list] = Layout::vertical([
        Constraint::Length(summary.height),
        Constraint::Length(1),
        Constraint::Min(0),
    ])
    .areas(inner);
    if divider.height > 0 {
        let line = format!("├{}┤", "─".repeat(inner.width.into()));
        frame.render_widget(
            Line::styled(line, border_style),
            Rect::new(area.x, divider.y, area.width, 1),
        );
    }

    if course.categories.is_empty() {
        draw_empty_state(frame, list, &[m.empty_categories], &[("c", m.new_category)]);
        return;
    }
    draw_rows(frame, app, course, area, list);
}

fn draw_rows(frame: &mut Frame, app: &App, course: &Course, panel: Rect, area: Rect) {
    let rows = app.detail_rows();
    let cursor = app
        .detail_cursor()
        .and_then(|cursor| rows.iter().position(|row| *row == cursor));

    // Lined up with the summary above.
    let area = Rect {
        width: area.width.saturating_sub(2).min(MAX_WIDTH),
        x: area.x + 1,
        ..area
    };
    let height = usize::from(area.height);
    let cards = rows
        .iter()
        .filter(|row| matches!(row, DetailRow::Category(_)))
        .count();
    // A box around each category while the whole course fits that way; a line
    // after its title when it does not. Blank rows between only if they are
    // free.
    let boxed = rows.len() + cards <= height;
    let bottoms = if boxed { cards } else { 0 };
    let airy = rows.len() + bottoms + cards.saturating_sub(1) <= height;

    let table = Table::new(app, course, area.width.into(), boxed);
    let mut items = Vec::new();
    let mut selected = None;
    for (i, row) in rows.iter().enumerate() {
        let is_selected = cursor == Some(i);
        if is_selected {
            selected = Some(items.len());
        }
        items.push(ListItem::new(table.line(*row, is_selected)));

        let closes = !matches!(rows.get(i + 1), Some(DetailRow::Evaluation(..)));
        if closes && boxed {
            items.push(ListItem::new(table.bottom()));
        }
        if closes && airy && i + 1 < rows.len() {
            items.push(ListItem::new(""));
        }
    }

    let total = items.len();
    let mut state = ListState::default().with_selected(selected);
    frame.render_stateful_widget(List::new(items), area, &mut state);

    // On the panel's own border.
    let track = Rect::new(panel.x, area.y, panel.width, area.height);
    draw_scrollbar(frame, track, total, height, state.offset());
}

// =============================================================================
// Rows
// =============================================================================

/// The measures every row shares, so names, grades and bars line up.
struct Table<'a> {
    course: &'a Course,
    result: CourseGradeResult,
    m: &'static Messages,
    ic: &'static IconSet,
    /// Inside the box, borders excluded.
    width: usize,
    boxed: bool,
    name_width: usize,
    bar_width: usize,
    /// What each pending evaluation should aim for.
    plan: Option<Plan>,
}

impl<'a> Table<'a> {
    fn new(app: &'a App, course: &'a Course, width: usize, boxed: bool) -> Self {
        let width = width.saturating_sub(2);
        let mut table = Self {
            course,
            result: course.compute_grade(),
            m: app.messages(),
            ic: icons(app.use_nerd_fonts),
            width,
            boxed,
            name_width: 0,
            bar_width: 0,
            plan: match course.path_to_pass() {
                PathToPass::Reachable { plan, .. } | PathToPass::GlobalExam { plan } => Some(plan),
                _ => None,
            },
        };

        let longest = course
            .categories
            .iter()
            .flat_map(|category| &category.evaluations)
            .map(|evaluation| INDENT + evaluation.name.chars().count())
            .max()
            .unwrap_or(0);
        // Three more for the leader, so every name gets some of it.
        table.name_width = (longest + 3)
            .clamp(16, NAME_MAX)
            .min(width.saturating_sub(GRADE_WIDTH));

        let notes = course
            .categories
            .iter()
            .enumerate()
            .flat_map(|(ci, c)| (0..c.evaluations.len()).map(move |ei| (ci, ei)))
            .map(|(ci, ei)| spans_width(&table.evaluation_notes(ci, ei)))
            .max()
            .unwrap_or(0);
        let room = width.saturating_sub(table.name_width + GRADE_WIDTH + 2 + notes);
        if room >= *BAR_WIDTH.start() {
            table.bar_width = room.min(*BAR_WIDTH.end());
        }
        table
    }

    fn line(&self, row: DetailRow, selected: bool) -> Line<'static> {
        match row {
            DetailRow::Category(ci) if ci < self.course.categories.len() => {
                self.category(ci, selected)
            }
            DetailRow::Category(_) => self.global_exam(selected),
            DetailRow::Evaluation(ci, ei) => self.evaluation(ci, ei, selected),
        }
    }

    fn failed_minimum(&self, ci: usize) -> Option<&FailedMinimum> {
        self.result
            .failed_minimums
            .iter()
            .find(|failed| failed.category_idx == ci && !failed.from_per_eval)
    }

    fn category_color(&self, ci: usize) -> Color {
        let t = theme();
        if self.failed_minimum(ci).is_some_and(|f| !f.still_open) {
            return t.status_override;
        }
        match self.course.categories[ci].is_passing(self.course.passing_grade) {
            Some(true) => t.status_pass,
            Some(false) => t.status_fail,
            None => t.text_muted,
        }
    }

    fn category(&self, ci: usize, selected: bool) -> Line<'static> {
        let t = theme();
        let category = &self.course.categories[ci];
        let warning = Style::default().fg(t.status_override);
        let muted = Style::default().fg(t.muted_on(selected));

        let mut notes = Vec::new();
        if category.evaluations.is_empty() {
            let mut hint = styled_keybindings(&[("n", self.m.new_eval)], t, u16::MAX).spans;
            hint.insert(
                0,
                Span::styled(format!("{} ", self.m.no_evaluations), muted),
            );
            notes.push(hint);
        } else {
            let mut progress =
                format!("{}/{}", category.graded_count(), category.evaluations.len());
            if category.rules.drop_lowest > 0 {
                progress.push_str(&format!(" (-{})", category.rules.drop_lowest));
            }
            notes.push(vec![Span::styled(progress, muted)]);
        }
        if let Some(failed) = self.failed_minimum(ci) {
            notes.push(vec![if failed.still_open {
                Span::styled(format!("{} {:.0}", self.m.minimum, failed.required), muted)
            } else {
                let text = format!("< {:.0} {}", failed.required, self.m.minimum_not_met);
                Span::styled(text, warning)
            }]);
        }
        if let Some(violation) = self.violation(ci) {
            let text = format!("{} {:.0}", self.m.eval_minimum, violation.required);
            notes.push(vec![Span::styled(text, warning)]);
        }
        let weights = category.total_eval_weight();
        if category.rules.weighted_evaluations && (weights - 100.0).abs() >= 0.01 {
            let text = format!("{} {weights:.0}%", self.m.eval_weights_warning);
            notes.push(vec![Span::styled(text, warning)]);
        }
        if !category.rules.is_default() {
            let text = format!("{}{}", self.ic.rules_active, self.m.rules_active);
            notes.push(vec![Span::styled(text, Style::default().fg(t.status_info))]);
        }

        let average = category
            .average_grade()
            .map_or("\u{2013}".to_string(), super::helpers::fmt_grade);
        self.title(
            Span::raw(category.name.clone()),
            Span::styled(
                format!("{:.0}%", category.weight),
                Style::default().fg(t.weight_label),
            ),
            notes,
            Span::styled(average, Style::default().fg(self.category_color(ci))),
            selected,
        )
    }

    /// The top of a card: name and weight on the left; grade, and before it
    /// whatever `notes` fit, on the right. The most telling note comes first
    /// and stays closest to the grade.
    fn title(
        &self,
        name: Span<'static>,
        weight: Span<'static>,
        notes: Vec<Vec<Span<'static>>>,
        grade: Span<'static>,
        selected: bool,
    ) -> Line<'static> {
        let border = Style::default().fg(theme().border_unfocused);
        let cursor = self.cursor(selected);
        // Around the parts: the cursor, a space after each side's text, and a
        // stretch of line that never disappears.
        let fixed = cursor.width() + weight.width() + grade.width() + 7;
        let name_room = self.width.saturating_sub(fixed);
        let name = Span::styled(
            truncate(&name.content, name_room),
            name.style.add_modifier(Modifier::BOLD),
        );

        let mut room = name_room.saturating_sub(name.width());
        let mut right = vec![grade.patch_style(Modifier::BOLD)];
        for note in notes {
            let width = spans_width(&note) + 2;
            if width > room {
                break;
            }
            room -= width;
            right.insert(0, Span::raw("  "));
            right.splice(0..0, note);
        }

        let mut inside = vec![cursor, name, Span::raw(" "), weight, Span::raw(" ")];
        let used = spans_width(&inside) + spans_width(&right) + 3;
        let line = "\u{2500}".repeat(self.width.saturating_sub(used));
        inside.push(Span::styled(line, border));
        inside.push(Span::raw(" "));
        inside.extend(right);
        inside.push(Span::raw(" "));
        inside.push(Span::styled("\u{2500}", border));
        self.enclose(["\u{256d}", "\u{256e}"], inside, selected)
    }

    /// Where the cursor shows on a title: on the line that leads into it.
    fn cursor(&self, selected: bool) -> Span<'static> {
        if selected {
            Span::raw(self.ic.highlight)
        } else if self.boxed {
            Span::styled("\u{2500} ", Style::default().fg(theme().border_unfocused))
        } else {
            Span::raw("  ")
        }
    }

    /// Put `inside` between two border characters, padded to the full width.
    /// The highlight stays inside, so the box is never broken by it.
    fn enclose(
        &self,
        [left, right]: [&'static str; 2],
        mut inside: Vec<Span<'static>>,
        selected: bool,
    ) -> Line<'static> {
        let t = theme();
        let padding = self.width.saturating_sub(spans_width(&inside));
        inside.push(Span::raw(" ".repeat(padding)));
        if selected {
            for span in &mut inside {
                span.style = span.style.bg(t.highlight_bg).add_modifier(Modifier::BOLD);
            }
        }
        let border = |symbol| {
            Span::styled(
                if self.boxed { symbol } else { " " },
                Style::default().fg(t.border_unfocused),
            )
        };
        inside.insert(0, border(left));
        inside.push(border(right));
        Line::from(inside)
    }

    fn bottom(&self) -> Line<'static> {
        Line::styled(
            format!("\u{2570}{}\u{256f}", "\u{2500}".repeat(self.width)),
            Style::default().fg(theme().border_unfocused),
        )
    }

    fn evaluation(&self, ci: usize, ei: usize, selected: bool) -> Line<'static> {
        let t = theme();
        let category = &self.course.categories[ci];
        let evaluation = &category.evaluations[ei];
        let muted = Style::default().fg(t.muted_on(selected));
        let dropped = self.is_dropped(ci, ei);
        let below_minimum = self.is_below_minimum(ci, ei);

        let color = match evaluation.grade {
            _ if dropped => t.muted_on(selected),
            Some(_) if below_minimum => t.status_override,
            Some(grade) if self.course.is_passing_grade(grade) => t.status_pass,
            Some(_) => t.status_fail,
            None => t.muted_on(selected),
        };
        let name_style = if dropped {
            muted.add_modifier(Modifier::CROSSED_OUT)
        } else {
            Style::default()
        };

        let room = self.name_width.saturating_sub(INDENT);
        let name = truncate(&evaluation.name, room);
        let leader = leader(room - name.chars().count());
        let mut spans = vec![
            Span::raw(if selected {
                format!(" {}", self.ic.highlight)
            } else {
                " ".repeat(INDENT)
            }),
            Span::styled(name, name_style),
            Span::styled(leader, Style::default().fg(t.popup_separator)),
            Span::styled(grade_cell(evaluation.grade), Style::default().fg(color)),
        ];
        if self.bar_width > 0 {
            spans.push(Span::raw("  "));
            spans.extend(self.evaluation_bar(ci, ei, color).spans);
        }
        spans.extend(self.evaluation_notes(ci, ei));
        self.enclose(["\u{2502}", "\u{2502}"], spans, selected)
    }

    /// The grade a pending evaluation should aim for: zero when the course
    /// passes without it, `None` when nothing is asked of it.
    fn target(&self, ci: usize, ei: usize) -> Option<f64> {
        self.plan.as_ref()?.grade_for(Pending::Evaluation(ci, ei))
    }

    /// The grade on a thin scale; for a pending evaluation, what to aim for.
    fn evaluation_bar(&self, ci: usize, ei: usize, color: Color) -> Line<'static> {
        let grade = self.course.categories[ci].evaluations[ei].grade;
        let shown = grade.unwrap_or(0.0);
        let goal = self.course.passing_grade;
        let mut bar = scale(shown, goal, shown, color, THIN, self.bar_width);
        if let Some(target) = self.target(ci, ei).filter(|target| *target > 0.0) {
            mark_target(&mut bar, target, theme().status_target);
        }
        bar
    }

    fn violation(&self, ci: usize) -> Option<&EvalViolation> {
        self.result
            .eval_violations
            .iter()
            .find(|violation| violation.category_idx == ci)
    }

    /// Whether the category discards this grade. One still to come counts as
    /// zero and so as the lowest, but nothing has been discarded yet.
    fn is_dropped(&self, ci: usize, ei: usize) -> bool {
        let category = &self.course.categories[ci];
        category.evaluations[ei].grade.is_some() && category.dropped_indices().contains(&ei)
    }

    fn is_below_minimum(&self, ci: usize, ei: usize) -> bool {
        self.violation(ci)
            .is_some_and(|violation| violation.failing_indices.contains(&ei))
    }

    /// Own weight, and why a grade does not count as it is.
    fn evaluation_notes(&self, ci: usize, ei: usize) -> Vec<Span<'static>> {
        let t = theme();
        let category = &self.course.categories[ci];
        let mut notes = Vec::new();
        if category.rules.weighted_evaluations {
            let weight = category.evaluations[ei].weight.unwrap_or(0.0);
            notes.push(Span::styled(
                format!("  {weight:.0}%"),
                Style::default().fg(t.weight_label),
            ));
        }
        if self.target(ci, ei) == Some(0.0) {
            notes.push(Span::styled(
                format!("  {}", self.m.not_needed),
                Style::default().fg(t.text_muted),
            ));
        } else if self.is_dropped(ci, ei) {
            notes.push(Span::styled(
                format!("  {}{}", self.ic.dropped, self.m.dropped),
                Style::default().fg(t.text_muted),
            ));
        } else if self.is_below_minimum(ci, ei) {
            notes.push(Span::styled(
                format!("  {}{}", self.ic.below_min, self.m.eval_below_min),
                Style::default().fg(t.status_override),
            ));
        }
        notes
    }

    fn global_exam(&self, selected: bool) -> Line<'static> {
        let t = theme();
        let m = self.m;
        let (color, note) = match self.result.grade_after_global {
            Some(after) => {
                let (color, verdict) = if self.course.is_passing_grade(after) {
                    (t.status_pass, m.passed)
                } else {
                    (t.status_fail, m.failed)
                };
                let after = Course::round_grade(after);
                (color, format!("{} {after:.0} {verdict}", m.global_result))
            }
            None => {
                let needed = self
                    .plan
                    .as_ref()
                    .and_then(|plan| plan.grade_for(Pending::GlobalExam));
                let note = needed.map(|grade| format!("{} {grade:.0}", m.need));
                (t.status_override, note.unwrap_or_default())
            }
        };
        let grade = self
            .course
            .global_exam_grade
            .map_or("\u{2013}".to_string(), |grade| format!("{grade:.0}"));
        let tint = Style::default().fg(color);
        self.title(
            Span::styled(m.global_exam, tint),
            Span::styled(
                global_weights(&self.course.global_policy),
                Style::default().fg(t.muted_on(selected)),
            ),
            vec![vec![Span::styled(note, tint)]],
            Span::styled(grade, tint),
            selected,
        )
    }
}

/// The share of the semester and of the exam, as "70/30".
fn global_weights(policy: &GlobalExamPolicy) -> String {
    match policy {
        GlobalExamPolicy::Weighted {
            semester_weight,
            global_weight,
        } => format!(
            "{:.0}/{:.0}",
            semester_weight * 100.0,
            global_weight * 100.0
        ),
        GlobalExamPolicy::ReplacesWorstGrade | GlobalExamPolicy::None => String::new(),
    }
}

fn spans_width(spans: &[Span]) -> usize {
    spans.iter().map(Span::width).sum()
}

/// Dots from a name to its grade.
fn leader(width: usize) -> String {
    match width {
        0..=2 => " ".repeat(width),
        _ => format!(" {} ", "\u{b7}".repeat(width - 2)),
    }
}

/// A grade aligned on its units, with its decimal only when it has one.
fn grade_cell(grade: Option<f64>) -> String {
    match grade {
        None => format!("{:>4}  ", "\u{2013}"),
        Some(grade) if (grade - grade.round()).abs() < 0.05 => format!("{grade:>4.0}  "),
        Some(grade) => format!("{grade:>6.1}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grades_line_up_on_their_units() {
        assert_eq!(grade_cell(Some(72.0)), "  72  ");
        assert_eq!(grade_cell(Some(72.5)), "  72.5");
        assert_eq!(grade_cell(Some(100.0)), " 100  ");
        assert_eq!(grade_cell(None).chars().count(), GRADE_WIDTH);
    }

    #[test]
    fn a_leader_fills_exactly_the_room_it_gets() {
        for width in 0..12 {
            assert_eq!(leader(width).chars().count(), width);
        }
        assert_eq!(leader(6), " ···· ");
    }
}
