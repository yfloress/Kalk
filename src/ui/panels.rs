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

//! Extracted panel rendering functions.
//!
//! Contains `draw_evaluations_panel` and `draw_footer`, split out from
//! `ui/mod.rs` to keep file sizes under the ~600-line guideline.

use super::keyhints::styled_keybindings;
use super::theme::theme;
use crate::app::{App, Focus, Screen};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
};

/// Show the pending status message in the given area.
///
/// Colour is driven by `status_severity` so the banner works correctly in
/// every supported language (a string-prefix check like `starts_with("Error")`
/// would not match localised messages such as "Advertencia").
pub(super) fn draw_status_banner(frame: &mut Frame, app: &App, area: Rect) {
    let t = theme();
    let Some(ref status) = app.status_message else {
        return;
    };
    let color = match app.status_severity {
        crate::app::StatusSeverity::Error => t.status_fail,
        crate::app::StatusSeverity::Warning => t.status_warn,
        crate::app::StatusSeverity::Info => t.status_info,
    };

    let footer = Paragraph::new(status.as_str())
        .style(Style::default().fg(color).add_modifier(Modifier::BOLD))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(t.border_type)
                .border_style(Style::default().fg(color)),
        );
    frame.render_widget(footer, area);
}

/// Reserve a bordered row for the footer, plus another for a pending status.
pub(super) fn footer_height(app: &App, area: Rect) -> u16 {
    // Leave at least three rows for the main content.
    if app.status_message.is_some() && area.height >= 9 {
        6
    } else {
        3
    }
}

/// Split `area` into a status strip and a keybinding row, or `None` when the
/// terminal is too short to show both at once.
pub(super) fn status_and_footer_rows(area: Rect) -> Option<(Rect, Rect)> {
    if area.height < 6 {
        return None;
    }
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(3)])
        .split(area);
    Some((rows[0], rows[1]))
}

/// Bordered block around a keybinding row, with the simulation badge.
fn render_keybinding_footer<'a>(
    frame: &mut Frame,
    line: Line<'a>,
    badge: Option<Span<'a>>,
    area: Rect,
) {
    let t = theme();
    let footer = Paragraph::new(with_badge(line, badge)).block(
        Block::default()
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(Style::default().fg(t.footer_border)),
    );
    frame.render_widget(footer, area);
}

/// The "what if" badge that leads the footer while a simulation runs, so it
/// is never mistaken for the real, saved state.
pub(super) fn simulation_badge(app: &App) -> Option<Span<'static>> {
    let t = theme();
    app.is_simulating().then(|| {
        Span::styled(
            format!(" {} ", app.messages().simulation_badge),
            Style::default()
                .fg(t.footer_border)
                .bg(t.status_target)
                .add_modifier(Modifier::BOLD),
        )
    })
}

/// Put `badge` in front of a keybinding row built for the remaining width.
pub(super) fn with_badge<'a>(mut line: Line<'a>, badge: Option<Span<'a>>) -> Line<'a> {
    if let Some(badge) = badge {
        line.spans.insert(0, Span::raw(" "));
        line.spans.insert(0, badge);
    }
    line
}

pub fn draw_footer(frame: &mut Frame, app: &App, area: Rect) {
    let m = app.messages();
    let t = theme();
    let badge = simulation_badge(app);
    // Inner width = total width minus 2 border columns, minus the badge
    let available_width = area
        .width
        .saturating_sub(2)
        .saturating_sub(badge.as_ref().map_or(0, |b| b.width() as u16 + 1));
    let simulate = if app.is_simulating() {
        m.simulation_exit
    } else {
        m.simulation_start
    };

    let line: Line = match &app.screen {
        Screen::Main => match app.focus {
            // Minimal footer: only the most common actions per focus.
            // Full keymap lives in the `?` help overlay so descriptions are
            // always readable here without falling back to compact mode.
            Focus::Courses if app.courses().is_empty() => styled_keybindings(
                &[
                    ("q", m.quit),
                    ("h", m.home_open),
                    ("n", m.new),
                    ("/", m.search_title),
                    ("?", m.help_open),
                ],
                t,
                available_width,
            ),
            Focus::Courses => styled_keybindings(
                &[
                    ("q", m.quit),
                    ("h", m.home_open),
                    ("n", m.new),
                    ("a", m.attendance_open),
                    ("Enter", m.edit),
                    ("d", m.delete),
                    ("s", simulate),
                    ("/", m.search_title),
                    ("?", m.help_open),
                ],
                t,
                available_width,
            ),
            Focus::Categories | Focus::Evaluations => styled_keybindings(
                &[
                    ("0-9", m.grade_short),
                    ("Enter", m.edit),
                    ("n", m.new_eval),
                    ("c", m.new_category),
                    ("d", m.delete),
                    ("s", simulate),
                    ("h", m.courses),
                    ("/", m.search_title),
                    ("?", m.help_open),
                ],
                t,
                available_width,
            ),
        },
        Screen::SelectingTemplate => {
            if app.is_user_template_selected() {
                styled_keybindings(
                    &[
                        ("\u{2191}/\u{2193}/Tab", m.select),
                        ("Enter", m.confirm),
                        ("d", m.delete),
                        ("Esc", m.cancel),
                    ],
                    t,
                    available_width,
                )
            } else {
                styled_keybindings(
                    &[
                        ("\u{2191}/\u{2193}/Tab", m.select),
                        ("Enter", m.confirm),
                        ("Esc", m.cancel),
                    ],
                    t,
                    available_width,
                )
            }
        }
        Screen::SelectingLanguage => styled_keybindings(
            &[
                ("\u{2191}/\u{2193}/Tab", m.select),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::EditingCategory { .. } => {
            let rules_hint = if app.show_advanced_rules {
                m.advanced_rules_hide
            } else {
                m.advanced_rules_show
            };
            styled_keybindings(
                &[
                    ("Tab", m.next_field),
                    ("Enter", m.confirm),
                    ("Esc", m.cancel),
                    ("Ctrl+R", rules_hint),
                    ("?", m.help_toggle),
                ],
                t,
                available_width,
            )
        }
        Screen::EditingCourse { .. } => styled_keybindings(
            &[
                ("Tab", m.next_field),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
                ("?", m.help_toggle),
            ],
            t,
            available_width,
        ),
        Screen::EditingEvaluation { .. } | Screen::SavingTemplate => styled_keybindings(
            &[
                ("Tab", m.next_field),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::ConfirmDelete | Screen::ConfirmDeleteTemplate => styled_keybindings(
            &[("Enter/y", m.confirm), ("Esc/n", m.cancel)],
            t,
            available_width,
        ),
        Screen::Settings => styled_keybindings(
            &[("Space", m.toggle), ("Enter", m.confirm), ("Esc", m.cancel)],
            t,
            available_width,
        ),
        Screen::BulkAddEvaluations => styled_keybindings(
            &[("Enter", m.confirm), ("Esc", m.cancel)],
            t,
            available_width,
        ),
        Screen::EnteringGlobalGrade => styled_keybindings(
            &[("Enter", m.confirm), ("Esc", m.cancel)],
            t,
            available_width,
        ),
        Screen::Help => styled_keybindings(&[("Esc/Enter/?", m.cancel)], t, available_width),
        // Home draws its own footer; these two are its popups.
        Screen::Home | Screen::Welcome | Screen::WelcomeFonts | Screen::ImportBackup => {
            styled_keybindings(&[("Esc", m.cancel)], t, available_width)
        }
        Screen::EditingAttendance => styled_keybindings(
            &[
                ("Tab", m.help_cycle_focus),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::EditingSemester { .. } => styled_keybindings(
            &[("Enter", m.confirm), ("Esc", m.cancel)],
            t,
            available_width,
        ),
        Screen::ConfirmDeleteSemester => styled_keybindings(
            &[("Enter/y", m.confirm), ("Esc/n", m.cancel)],
            t,
            available_width,
        ),
        Screen::ImportPrompt => styled_keybindings(
            &[
                ("c", m.import_step1_copied),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::Searching => styled_keybindings(
            &[
                ("↑↓", m.help_move_updown),
                ("Enter", m.confirm),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::ImportPaste => styled_keybindings(
            &[
                ("F2", m.import_validate),
                ("F3", m.import_step2_back),
                ("Esc", m.cancel),
            ],
            t,
            available_width,
        ),
        Screen::ImportPreview => styled_keybindings(
            &[("Enter", m.confirm), ("b", m.cancel), ("Esc", m.cancel)],
            t,
            available_width,
        ),
    };

    // A status message takes a strip of its own above the keybinding row, so
    // the keymap stays readable while the message is on screen. When the
    // terminal cannot fit both, the banner keeps the whole area.
    if app.status_message.is_some() {
        match status_and_footer_rows(area) {
            Some((banner_area, footer_area)) => {
                draw_status_banner(frame, app, banner_area);
                render_keybinding_footer(frame, line, badge, footer_area);
            }
            None => draw_status_banner(frame, app, area),
        }
        return;
    }

    render_keybinding_footer(frame, line, badge, area);
}
