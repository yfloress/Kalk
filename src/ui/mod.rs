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

//! User interface rendering using Ratatui.
//!
//! This module handles the main layout and the courses/categories panels.
//! The evaluations panel and footer live in `panels`, popup dialogs in `popups`,
//! rendering helpers and formatting in `helpers`.
//! Icon sets live in `icons`, colour themes in `theme`.
//! All calculation logic lives in `model/` — this module only formats and renders.

mod attendance_popup;
mod backup_popup;
mod big_number;
mod course_category_forms;
mod course_summary;
mod empty_state;
mod eval_popups;
mod form_view;
mod help_popup;
pub(crate) mod helpers;
mod home;
mod home_metrics;
pub(crate) mod icons;
pub(crate) mod keyhints;
mod owl;
pub(crate) mod panels;
mod popups;
mod popups_import;
mod search_popup;
mod settings_popup;
mod surfaces;
pub(crate) mod theme;
mod transitions;
mod welcome;
mod wordmark;
pub(crate) use help_popup::help_max_scroll;
pub use transitions::{Motion, Transitions};

use crate::app::{App, Focus, Screen};
use crate::model::{Course, CourseOutcome, GlobalExamPolicy, MAX_GRADE, NeededGradeStatus};
use attendance_popup::draw_attendance_popup;
use course_category_forms::{draw_category_popup, draw_course_popup};
use course_summary::{draw_course_summary, summary_height};
use empty_state::draw_empty_state;
use eval_popups::{draw_bulk_add_popup, draw_evaluation_popup, draw_global_grade_popup};
use help_popup::draw_help_popup;
use helpers::{draw_scrollbar, focused_border_style, truncate};
use home::{draw_delete_semester_popup, draw_semester_popup};
use icons::icons;
use panels::{draw_evaluations_panel, draw_footer};
use popups::{
    draw_delete_popup, draw_delete_template_popup, draw_language_popup, draw_save_template_popup,
    draw_template_popup,
};
pub(crate) use popups_import::import_preview_max_scroll;
use popups_import::{draw_import_paste, draw_import_preview, draw_import_prompt};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState},
};
use settings_popup::draw_settings_popup;
use theme::theme;

#[cfg(test)]
mod tests;

// =============================================================================
// Main Draw
// =============================================================================

/// Main UI rendering function. `motion` carries what is still moving; at rest
/// it is empty and `app` is drawn as it is.
pub fn draw(frame: &mut Frame, app: &App, motion: &Motion) {
    if matches!(app.screen, Screen::Welcome | Screen::WelcomeFonts) {
        welcome::draw_welcome(frame, app, motion, app.screen == Screen::WelcomeFonts);
        return;
    }

    // Home replaces the whole layout rather than overlaying it, and its own
    // popups belong on top of Home — not on top of the three-panel view.
    let home_overlay = (app.return_screen == Screen::Home
        && matches!(
            app.screen,
            Screen::Settings | Screen::SelectingLanguage | Screen::Help
        ))
        || (app.screen == Screen::Searching
            && app
                .search
                .as_ref()
                .is_some_and(|s| s.origin == Screen::Home));
    if home_overlay
        || matches!(
            app.screen,
            Screen::Home
                | Screen::EditingSemester { .. }
                | Screen::ConfirmDeleteSemester
                | Screen::ImportBackup
        )
    {
        home::draw_home(frame, app, motion);
        match &app.screen {
            Screen::EditingSemester { is_new } => draw_semester_popup(frame, app, *is_new),
            Screen::ConfirmDeleteSemester => draw_delete_semester_popup(frame, app),
            Screen::ImportBackup => backup_popup::draw_import_backup_popup(frame, app),
            Screen::Settings => draw_settings_popup(frame, app),
            Screen::SelectingLanguage => draw_language_popup(frame, app),
            Screen::Help => draw_help_popup(frame, app),
            Screen::Searching => search_popup::draw_search_popup(frame, app),
            _ => {}
        }
        return;
    }

    let areas = main_areas(app, frame.area());
    draw_courses_panel(frame, app, areas.courses);
    draw_categories_panel(frame, app, motion, areas.categories);
    draw_evaluations_panel(frame, app, areas.evaluations);
    draw_footer(frame, app, areas.footer);

    // Draw popups on top
    match &app.screen {
        Screen::SelectingTemplate => draw_template_popup(frame, app),
        Screen::EditingCourse { is_new } => draw_course_popup(frame, app, *is_new),
        Screen::EditingCategory { is_new } => draw_category_popup(frame, app, *is_new),
        Screen::EditingEvaluation { is_new } => draw_evaluation_popup(frame, app, *is_new),
        Screen::ConfirmDelete => draw_delete_popup(frame, app),
        Screen::ConfirmDeleteTemplate => draw_delete_template_popup(frame, app),
        Screen::SavingTemplate => draw_save_template_popup(frame, app),
        Screen::SelectingLanguage => draw_language_popup(frame, app),
        Screen::Settings => draw_settings_popup(frame, app),
        Screen::Searching => search_popup::draw_search_popup(frame, app),
        Screen::BulkAddEvaluations => draw_bulk_add_popup(frame, app),
        Screen::EnteringGlobalGrade => draw_global_grade_popup(frame, app),
        Screen::EditingAttendance => draw_attendance_popup(frame, app),
        Screen::Help => draw_help_popup(frame, app),
        Screen::ImportPrompt => draw_import_prompt(frame, app),
        Screen::ImportPaste => draw_import_paste(frame, app),
        Screen::ImportPreview => draw_import_preview(frame, app),
        Screen::Home
        | Screen::EditingSemester { .. }
        | Screen::ConfirmDeleteSemester
        | Screen::ImportBackup
        | Screen::Welcome
        | Screen::WelcomeFonts
        | Screen::Main => {}
    }
}

// =============================================================================
// Main Layout
// =============================================================================

/// Where each part of the main screen goes.
struct MainAreas {
    courses: Rect,
    categories: Rect,
    evaluations: Rect,
    footer: Rect,
}

/// Three columns for the Course -> Category -> Evaluation hierarchy, over the
/// footer.
fn main_areas(app: &App, area: Rect) -> MainAreas {
    let rows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(panels::footer_height(app, area)),
    ])
    .split(area);

    // The courses take what their longest row needs, but never so much that
    // the other two columns stop being readable.
    let title_width = courses_title(app).chars().count() as u16 + 2;
    let longest = app
        .courses()
        .iter()
        .map(|course| CourseRow::new(course).full_width())
        .max()
        .unwrap_or(0) as u16;
    let highlight = icons(app.use_nerd_fonts).highlight.chars().count() as u16;
    let courses = (longest + highlight + 2)
        .max(title_width)
        .clamp(12, 38)
        .min((area.width * 3 / 10).max(title_width));

    let columns = Layout::horizontal([
        Constraint::Length(courses),
        Constraint::Fill(3),
        Constraint::Fill(2),
    ])
    .split(rows[0]);
    MainAreas {
        courses: columns[0],
        categories: columns[1],
        evaluations: columns[2],
        footer: rows[1],
    }
}

/// The two columns that show the selected course.
fn course_panels(app: &App, area: Rect) -> Rect {
    let areas = main_areas(app, area);
    areas.categories.union(areas.evaluations)
}

/// The summary block of the selected course, when there is one.
fn summary_area(app: &App, area: Rect) -> Option<Rect> {
    app.current_course()?;
    let column = main_areas(app, area).categories;
    Some(Rect {
        height: summary_height(column).min(column.height),
        ..column
    })
}

// =============================================================================
// Panel Drawing
// =============================================================================

fn courses_title(app: &App) -> String {
    let ic = icons(app.use_nerd_fonts);
    let m = app.messages();
    format!(" {}{} ({}) ", ic.course, m.courses, app.courses().len())
}

/// The texts of one row in the courses panel.
struct CourseRow<'a> {
    name: &'a str,
    grade: String,
    /// Graded evaluations out of all of them; empty without any.
    progress: String,
}

impl<'a> CourseRow<'a> {
    /// Accent bar shown before each course.
    const ACCENT: &'static str = "\u{258E} ";

    fn new(course: &'a Course) -> Self {
        let graded: usize = course.categories.iter().map(|c| c.graded_count()).sum();
        let total: usize = course.categories.iter().map(|c| c.evaluations.len()).sum();
        Self {
            name: &course.name,
            grade: match course.final_grade() {
                Some(grade) => format!(" {:.0}", Course::round_grade(grade)),
                None => " -".to_string(),
            },
            progress: if total > 0 {
                format!(" {graded}/{total}")
            } else {
                String::new()
            },
        }
    }

    fn full_width(&self) -> usize {
        [Self::ACCENT, self.name, &self.grade, &self.progress]
            .iter()
            .map(|part| part.chars().count())
            .sum()
    }

    /// Fit the row in `width`: the progress goes first, then the end of the
    /// name. The grade always stays.
    fn fit(mut self, width: usize) -> (String, String, String) {
        if self.full_width() > width {
            self.progress.clear();
        }
        let excess = self.full_width().saturating_sub(width);
        let name_width = self.name.chars().count().saturating_sub(excess);
        (truncate(self.name, name_width), self.grade, self.progress)
    }
}

fn draw_courses_panel(frame: &mut Frame, app: &App, area: Rect) {
    let t = theme();
    let ic = icons(app.use_nerd_fonts);
    let is_focused = app.focus == Focus::Courses;
    let border_style = focused_border_style(is_focused);
    let row_width = usize::from(area.width)
        .saturating_sub(2)
        .saturating_sub(ic.highlight.chars().count());

    let items: Vec<ListItem> = app
        .courses()
        .iter()
        .enumerate()
        .map(|(idx, c)| {
            let muted = t.muted_on(app.selected_course == Some(idx));
            let true_color = match c.outcome() {
                CourseOutcome::NoData => t.text_muted,
                CourseOutcome::Passing => t.status_pass,
                CourseOutcome::Failing => t.status_fail,
                CourseOutcome::PendingGlobal => t.status_override,
            };

            let (name, grade, progress) = CourseRow::new(c).fit(row_width);
            let spans = vec![
                Span::styled(CourseRow::ACCENT, Style::default().fg(true_color)),
                Span::styled(name, Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(grade, Style::default().fg(true_color)),
                Span::styled(progress, Style::default().fg(muted)),
            ];
            ListItem::new(Line::from(spans))
        })
        .collect();

    let title = courses_title(app);
    let list = List::new(items)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(t.border_type)
                .border_style(border_style),
        )
        .highlight_style(
            Style::default()
                .bg(t.highlight_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(ic.highlight);

    let mut state = ListState::default();
    state.select(app.selected_course);

    frame.render_stateful_widget(list, area, &mut state);
    if app.courses().is_empty() {
        draw_empty_state(frame, area.inner(Margin::new(1, 1)), &[], &[]);
    }
    // The state's offset is known only after rendering; the scrollbar then
    // marks how far into the course list the window sits.
    draw_scrollbar(
        frame,
        area,
        app.courses().len(),
        area.height.saturating_sub(2) as usize,
        state.offset(),
    );
}

fn draw_categories_panel(frame: &mut Frame, app: &App, motion: &Motion, area: Rect) {
    let m = app.messages();
    let t = theme();
    let ic = icons(app.use_nerd_fonts);
    let is_focused = app.focus == Focus::Categories;
    let border_style = focused_border_style(is_focused);

    let Some(course) = app.current_course() else {
        let block = Block::default()
            .title(format!(" {}{} ", ic.category, m.categories))
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(border_style);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        draw_empty_state(
            frame,
            inner,
            &[m.empty_courses, m.empty_courses_detail],
            &[("n", m.new), ("h", m.home_open)],
        );
        return;
    };

    let chunks = Layout::vertical([Constraint::Length(summary_height(area)), Constraint::Min(0)])
        .split(area);
    draw_course_summary(frame, app, course, motion, area);
    let grade_result = course.compute_grade();

    // Category list — use grade_result to show failed minimums and eval violations
    let passing_grade = course.passing_grade;
    // Inner width of the categories panel (excluding borders)
    let panel_inner_w = area.width.saturating_sub(2) as usize;
    let narrow = panel_inner_w < 50;
    let mut items: Vec<ListItem> = course
        .categories
        .iter()
        .enumerate()
        .map(|(cat_idx, cat)| {
            let muted = t.muted_on(app.selected_category == Some(cat_idx));
            let avg = cat
                .average_grade()
                .map(|g| format!("{:.1}", g))
                .unwrap_or_else(|| "-".to_string());

            let mut progress = if narrow {
                format!("{}/{}", cat.graded_count(), cat.evaluations.len())
            } else {
                format!(
                    "{}/{} {}",
                    cat.graded_count(),
                    cat.evaluations.len(),
                    m.graded
                )
            };

            // Show drop count in progress
            if cat.rules.drop_lowest > 0 {
                progress.push_str(&format!(" (-{})", cat.rules.drop_lowest));
            }

            // Check if this category has a failed minimum in the grade result.
            // Skip per-eval violations here — they are already shown via the
            // "(! bajo min)" indicator on the name line.  Showing them again
            // with "avg < required" produces confusing text (e.g. "78.0 < 50").
            let failed_min = grade_result
                .failed_minimums
                .iter()
                .find(|fm| fm.category_idx == cat_idx && !fm.from_per_eval);

            // Check if this category has eval violations in the grade result
            let eval_violation = grade_result
                .eval_violations
                .iter()
                .find(|ev| ev.category_idx == cat_idx && !ev.failing_indices.is_empty());
            let has_eval_violations = eval_violation.is_some();

            // Color based on passing status, but override with override colour if minimum not met
            let avg_color = if failed_min.is_some() {
                t.status_override
            } else {
                match cat.is_passing(passing_grade) {
                    Some(true) => t.status_pass,
                    Some(false) => t.status_fail,
                    None => t.text_muted,
                }
            };

            // Coloured accent bar mirrors the one on the courses panel — it
            // reflects this category's pass/fail/override status at a glance.
            let accent = Span::styled("\u{258E} ", Style::default().fg(avg_color));

            // Build name line with optional rules indicator
            let mut name_spans = vec![
                accent,
                Span::styled(&cat.name, Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!(" ({:.0}%)", cat.weight),
                    Style::default().fg(t.weight_label),
                ),
            ];
            if !cat.rules.is_default() {
                name_spans.push(Span::styled(
                    format!(" [{}{}]", ic.rules_active, m.rules_active),
                    Style::default().fg(t.status_info),
                ));
            }
            if has_eval_violations {
                // In narrow mode, just show the icon; in wide mode, show icon + label
                let violation_text = if narrow {
                    format!(" {}", ic.below_min)
                } else {
                    format!(" ({}{})", ic.below_min, m.eval_below_min)
                };
                name_spans.push(Span::styled(
                    violation_text,
                    Style::default().fg(t.status_override),
                ));
            }

            // Build avg line with optional minimum warning. The extra two
            // spaces of indent align this line with the start of the name
            // after the accent bar above.
            let mut avg_spans = vec![
                Span::raw(format!("    {}: ", m.avg)),
                Span::styled(avg, Style::default().fg(avg_color)),
                Span::styled(format!(" · {}", progress), Style::default().fg(muted)),
            ];
            if let Some(fm) = failed_min {
                // In narrow mode, show a short hint; in wide mode, show full text
                let min_text = if narrow {
                    format!(" <{:.0}", fm.required)
                } else {
                    format!(
                        " {:.1} < {:.0} {}",
                        fm.average, fm.required, m.minimum_not_met
                    )
                };
                avg_spans.push(Span::styled(
                    min_text,
                    Style::default().fg(t.status_override),
                ));
            } else if let Some(ev) = eval_violation {
                // Per-eval violation: show "<REQUIRED"
                avg_spans.push(Span::styled(
                    format!(" <{:.0}", ev.required),
                    Style::default().fg(t.status_override),
                ));
            }

            ListItem::new(vec![Line::from(name_spans), Line::from(avg_spans)])
        })
        .collect();

    // Virtual "Global" category row — shown when the course needs a global exam
    if app.shows_virtual_global() {
        // The virtual row sits right after the real categories.
        let muted = t.muted_on(app.selected_category == Some(course.categories.len()));
        let global_grade_text = match course.global_exam_grade {
            Some(g) => format!("{:.1}", g),
            None => "-".to_string(),
        };
        let progress = if course.global_exam_grade.is_some() {
            "1/1".to_string()
        } else {
            "0/1".to_string()
        };

        // Determine colour: pass/fail after global, or override if not yet taken
        let global_color = if let Some(after) = grade_result.grade_after_global {
            if course.is_passing_grade(after) {
                t.status_pass
            } else {
                t.status_fail
            }
        } else {
            // Not taken yet — check if achievable
            let needed = course.needed_global_grade();
            if matches!(needed.status, NeededGradeStatus::Failure) {
                t.status_fail
            } else {
                t.status_override
            }
        };

        // Build needed-grade hint
        let needed_hint = if course.global_exam_grade.is_none() {
            let needed = course.needed_global_grade();
            match needed.status {
                NeededGradeStatus::Warning => needed
                    .value
                    .map(|v| format!(" · {} {:.0}", m.need, v.ceil()))
                    .unwrap_or_default(),
                NeededGradeStatus::Failure => needed
                    .value
                    .filter(|&v| v > MAX_GRADE)
                    .map(|v| {
                        format!(
                            " · {}: {} ({})",
                            m.global_needed,
                            v.ceil() as i32,
                            m.need_grade_impossible
                        )
                    })
                    .unwrap_or_else(|| format!(" · {}: {}", m.global_needed, m.cannot_pass)),
                _ => String::new(),
            }
        } else {
            String::new()
        };

        let global_policy_hint = match &course.global_policy {
            GlobalExamPolicy::Weighted {
                semester_weight,
                global_weight,
            } => format!(
                " ({:.0}/{:.0})",
                semester_weight * 100.0,
                global_weight * 100.0
            ),
            GlobalExamPolicy::ReplacesWorstGrade => format!(" ({})", m.global_policy_replaces),
            GlobalExamPolicy::None => String::new(),
        };

        // Same accent treatment as regular categories — keeps the visual
        // language consistent for the virtual global row.
        let accent = Span::styled("\u{258E} ", Style::default().fg(global_color));
        let name_spans = vec![
            accent,
            Span::styled(
                m.global_exam,
                Style::default()
                    .add_modifier(Modifier::BOLD)
                    .fg(global_color),
            ),
            Span::styled(global_policy_hint, Style::default().fg(muted)),
        ];
        let avg_spans = vec![
            Span::raw(format!("    {}: ", m.metric_global)),
            Span::styled(global_grade_text, Style::default().fg(global_color)),
            Span::styled(
                format!(" · {}{}", progress, needed_hint),
                Style::default().fg(muted),
            ),
        ];
        items.push(ListItem::new(vec![
            Line::from(name_spans),
            Line::from(avg_spans),
        ]));
    }

    let visible_count = items.len();
    let title = format!(" {}{} ({}) ", ic.category, m.categories, visible_count);
    let list = List::new(items)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(t.border_type)
                .border_style(border_style),
        )
        .highlight_style(
            Style::default()
                .bg(t.highlight_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(ic.highlight);

    if visible_count == 0 {
        frame.render_widget(list, chunks[1]);
        let key = if is_focused {
            ("n", m.new_category)
        } else {
            ("l", m.categories)
        };
        let inner = chunks[1].inner(Margin::new(1, 1));
        draw_empty_state(frame, inner, &[m.empty_categories], &[key]);
        return;
    }

    let mut state = ListState::default();
    state.select(app.selected_category);

    frame.render_stateful_widget(list, chunks[1], &mut state);
    // Category entries are two rows each, so the scrollbar counts rows, not
    // items — double both item counts to keep the units consistent.
    draw_scrollbar(
        frame,
        chunks[1],
        visible_count * 2,
        chunks[1].height.saturating_sub(2) as usize,
        state.offset() * 2,
    );
}
