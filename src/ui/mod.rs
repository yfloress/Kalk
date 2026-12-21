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
mod course_detail;
mod course_summary;
mod dashboard;
mod empty_state;
mod eval_popups;
mod form_view;
mod help_popup;
pub(crate) mod helpers;
mod home;
pub(crate) mod icons;
pub(crate) mod keyhints;
mod owl;
pub(crate) mod panels;
mod popups;
mod popups_import;
mod scale;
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
use crate::model::Course;
use attendance_popup::draw_attendance_popup;
use course_category_forms::{draw_category_popup, draw_course_popup};
use course_detail::{draw_course_detail, summary_rect};
use course_summary::path_color;
use empty_state::draw_empty_state;
use eval_popups::{draw_bulk_add_popup, draw_evaluation_popup, draw_global_grade_popup};
use help_popup::draw_help_popup;
use helpers::{draw_scrollbar, focused_border_style, truncate};
use home::{draw_delete_semester_popup, draw_semester_popup};
use icons::icons;
use panels::draw_footer;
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
    draw_course_panel(frame, app, motion, areas.course);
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
    course: Rect,
    footer: Rect,
}

/// The list of courses and the selected one side by side, over the footer.
fn main_areas(app: &App, area: Rect) -> MainAreas {
    let rows = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(panels::footer_height(app, area)),
    ])
    .split(area);

    // The courses take what their longest row needs, but never so much that
    // the course itself stops being readable.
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

    let columns =
        Layout::horizontal([Constraint::Length(courses), Constraint::Min(0)]).split(rows[0]);
    MainAreas {
        courses: columns[0],
        course: columns[1],
        footer: rows[1],
    }
}

/// The panel that shows the selected course.
fn course_panel(app: &App, area: Rect) -> Rect {
    main_areas(app, area).course
}

/// The summary block of the selected course, when there is one.
fn summary_area(app: &App, area: Rect) -> Option<Rect> {
    app.current_course()?;
    Some(summary_rect(course_panel(app, area)))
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
            let color = path_color(&c.path_to_pass());

            let (name, grade, progress) = CourseRow::new(c).fit(row_width);
            let spans = vec![
                Span::styled(CourseRow::ACCENT, Style::default().fg(color)),
                Span::styled(name, Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(grade, Style::default().fg(color)),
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

/// The course panel, or how to start when there is no course to show.
fn draw_course_panel(frame: &mut Frame, app: &App, motion: &Motion, area: Rect) {
    if let Some(course) = app.current_course() {
        draw_course_detail(frame, app, course, motion, area);
        return;
    }
    let m = app.messages();
    let t = theme();
    let block = Block::default()
        .borders(Borders::ALL)
        .border_type(t.border_type)
        .border_style(focused_border_style(app.focus != Focus::Courses));
    let inner = block.inner(area);
    frame.render_widget(block, area);
    draw_empty_state(
        frame,
        inner,
        &[m.empty_courses, m.empty_courses_detail],
        &[("n", m.new), ("h", m.home_open)],
    );
}
