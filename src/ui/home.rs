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

//! Home screen: the semester list and the dashboard metrics for the selected
//! one.  All figures come from `model::SemesterMetrics` — nothing is computed
//! here.

use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::Style,
    widgets::{Block, Borders, Clear, Paragraph},
};

use crate::app::App;
use crate::model::{Course, cumulative_average};

use super::dashboard::draw_dashboard;
use super::empty_state::draw_empty_state;
use super::helpers::{
    centered_rows, focused_border_style, render_delete_confirmation, render_input_field,
};
use super::icons::icons;
use super::keyhints::{render_hint, styled_keybindings};
use super::surfaces::popup_block;
use super::theme::theme;
use super::transitions::Motion;
use super::wheel::{WheelItem, draw_wheel};
use super::wordmark::{WORDMARK_HEIGHT, WORDMARK_WIDTH, draw_wordmark};

pub fn draw_home(frame: &mut Frame, app: &App, motion: &Motion) {
    let [semesters, dashboard, footer] = home_areas(app, frame.area());
    draw_semester_list(frame, app, motion, semesters);
    draw_dashboard(frame, app, motion, dashboard);
    draw_home_footer(frame, app, footer);
}

/// The semester list, the dashboard and the footer.
fn home_areas(app: &App, area: Rect) -> [Rect; 3] {
    let [body, footer] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(super::panels::footer_height(app, area)),
    ])
    .areas(area);
    let [semesters, dashboard] =
        Layout::horizontal([Constraint::Length(24), Constraint::Min(0)]).areas(body);
    [semesters, dashboard, footer]
}

/// The panel that shows the selected semester.
pub(super) fn dashboard_panel(app: &App, area: Rect) -> Rect {
    home_areas(app, area)[1]
}

fn draw_semester_list(frame: &mut Frame, app: &App, motion: &Motion, area: Rect) {
    let m = app.messages();
    let t = theme();
    let ic = icons(app.use_nerd_fonts);
    let title = format!(" {}{} ({}) ", ic.course, m.semesters, app.semesters.len());
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(t.border_type)
        .border_style(focused_border_style(true));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let items: Vec<WheelItem> = app
        .semesters
        .iter()
        .map(|semester| {
            let count = semester.courses.len();
            let noun = if count == 1 {
                m.course_singular
            } else {
                m.course_plural
            };
            let average = cumulative_average(std::slice::from_ref(semester));
            WheelItem {
                name: semester.name.clone(),
                value: average.map_or("\u{2013}".to_string(), |average| {
                    format!("{:.0}", Course::round_grade(average))
                }),
                detail: format!("\u{b7} {count} {noun}"),
                color: t.status_info,
            }
        })
        .collect();
    draw_wheel(
        frame,
        &items,
        app.selected_semester,
        motion.turn,
        true,
        m.list_start,
        inner,
    );
}

/// A semester without courses: the wordmark, and how to go on.
pub(super) fn draw_empty_semester(frame: &mut Frame, app: &App, motion: &Motion, area: Rect) {
    let m = app.messages();
    let art_rows = if area.height >= WORDMARK_HEIGHT + 4 && area.width >= WORDMARK_WIDTH {
        WORDMARK_HEIGHT + 1
    } else {
        0
    };
    let [_, art, text, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(art_rows),
        Constraint::Length(3),
        Constraint::Fill(1),
    ])
    .areas(area);
    draw_wordmark(frame, art, motion.shine);
    draw_empty_state(
        frame,
        text,
        &[m.home_no_courses],
        &[("Enter", m.semester_open)],
    );
}

fn draw_home_footer(frame: &mut Frame, app: &App, area: Rect) {
    // Home is where a session starts, so a load error must surface here.
    // The banner gets a strip of its own so the keymap below it stays
    // visible; too short for both, the banner keeps the whole area.
    let mut target = area;
    if app.status_message.is_some() {
        match super::panels::status_and_footer_rows(area) {
            Some((banner_area, footer_area)) => {
                super::panels::draw_status_banner(frame, app, banner_area);
                target = footer_area;
            }
            None => {
                super::panels::draw_status_banner(frame, app, area);
                return;
            }
        }
    }

    let m = app.messages();
    let t = theme();

    // Only the essentials; renaming and reordering live in the `?` overlay.
    // `?` stays last so the width ladder never drops it.
    let keys = [
        ("j/k", m.help_move_updown),
        ("Enter", m.semester_open),
        ("n", m.semester_new),
        ("d", m.semester_delete),
        ("e", m.backup_export),
        ("i", m.backup_import),
        ("Esc", m.help_close_popup),
        ("/", m.search_title),
        ("?", m.help_open),
    ];

    let badge = super::panels::simulation_badge(app);
    let width = area
        .width
        .saturating_sub(2)
        .saturating_sub(badge.as_ref().map_or(0, |b| b.width() as u16 + 1));
    let line = super::panels::with_badge(styled_keybindings(&keys, t, width), badge);

    let footer = Paragraph::new(line).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(Style::default().fg(t.footer_border)),
    );
    frame.render_widget(footer, target);
}

// =============================================================================
// Semester popups
// =============================================================================

/// Single-field form for creating or renaming a semester.
pub fn draw_semester_popup(frame: &mut Frame, app: &App, is_new: bool) {
    let m = app.messages();

    let area = centered_rows(50, 6, frame.area());
    frame.render_widget(Clear, area);

    let title = if is_new {
        m.semester_new
    } else {
        m.semester_rename
    };
    let block = popup_block(format!(" {} ", title));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(inner);

    render_input_field(
        frame,
        app,
        m.semester_name_label,
        &app.edit_name,
        true,
        rows[0],
    );

    render_hint(frame, &[("Enter", m.confirm), ("Esc", m.cancel)], rows[1]);
}

pub fn draw_delete_semester_popup(frame: &mut Frame, app: &App) {
    let m = app.messages();
    let semester = app.current_semester();
    let count = semester.courses.len();
    let label = if count == 1 {
        m.course_singular
    } else {
        m.course_plural
    };

    let warning = format!("{} ({} {})", m.semester_delete_warning, count, label);

    render_delete_confirmation(
        frame,
        m.confirm_delete,
        m.semester_delete,
        &warning,
        m.confirm,
        m.cancel,
        app.use_nerd_fonts,
    );
}
