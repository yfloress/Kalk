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
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph},
};

use crate::app::App;
use crate::model::cumulative_average;

use super::dashboard::draw_dashboard;
use super::empty_state::draw_empty_state;
use super::helpers::{
    centered_rows, draw_scrollbar, focused_border_style, render_delete_confirmation,
    render_input_field, truncate,
};
use super::icons::icons;
use super::keyhints::{render_hint, styled_keybindings};
use super::surfaces::popup_block;
use super::theme::theme;
use super::transitions::Motion;
use super::wordmark::{WORDMARK_HEIGHT, WORDMARK_WIDTH, draw_wordmark};

pub fn draw_home(frame: &mut Frame, app: &App, motion: &Motion) {
    let [semesters, dashboard, footer] = home_areas(app, frame.area());
    draw_semester_list(frame, app, semesters);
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

fn draw_semester_list(frame: &mut Frame, app: &App, area: Rect) {
    let m = app.messages();
    let t = theme();
    let ic = icons(app.use_nerd_fonts);

    let width = usize::from(area.width)
        .saturating_sub(3)
        .saturating_sub(ic.highlight.chars().count());

    let items: Vec<ListItem> = app
        .semesters
        .iter()
        .map(|s| {
            let average = cumulative_average(std::slice::from_ref(s))
                .map(|average| format!("{average:.0}"))
                .unwrap_or_default();
            // The averages line up against the right border.
            let name = truncate(&s.name, width.saturating_sub(4));
            let padding = width.saturating_sub(name.chars().count());
            Line::from(vec![
                Span::styled(name, Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(
                    format!("{average:>padding$}"),
                    Style::default().fg(t.text_secondary),
                ),
            ])
        })
        .map(ListItem::new)
        .collect();

    let title = format!(" {}{} ({}) ", ic.course, m.semesters, app.semesters.len());
    let list = List::new(items)
        .block(
            Block::default()
                .title(title)
                .borders(Borders::ALL)
                .border_type(t.border_type)
                .border_style(focused_border_style(true)),
        )
        .highlight_style(
            Style::default()
                .bg(t.highlight_bg)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(ic.highlight);

    let mut state = ListState::default();
    state.select(Some(app.selected_semester));
    frame.render_stateful_widget(list, area, &mut state);
    // Marks how far into the semester list the window sits.
    draw_scrollbar(
        frame,
        area,
        app.semesters.len(),
        area.height.saturating_sub(2) as usize,
        state.offset(),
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
