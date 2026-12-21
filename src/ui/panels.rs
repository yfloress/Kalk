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

use super::empty_state::draw_empty_state;
use super::helpers::{draw_scrollbar, fmt_grade, focused_border_style};
use super::icons::icons;
use super::keyhints::styled_keybindings;
use super::theme::theme;
use crate::app::{App, Focus, Screen};
use crate::model::{GlobalExamPolicy, MAX_GRADE, NeededGradeStatus};
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Paragraph, Row, Table, TableState, Wrap},
};

// =============================================================================
// Evaluations Panel
// =============================================================================

pub fn draw_evaluations_panel(frame: &mut Frame, app: &App, area: Rect) {
    let m = app.messages();
    let t = theme();
    let ic = icons(app.use_nerd_fonts);
    let is_focused = app.focus == Focus::Evaluations;
    let border_style = focused_border_style(is_focused);
    let selected_cat_idx = app.selected_category;

    // Virtual global category — render a dedicated panel instead of the
    // normal evaluations table.
    if app.is_on_virtual_global() {
        draw_virtual_global_panel(frame, app, area);
        return;
    }

    let Some(category) = app.current_category() else {
        let block = Block::default()
            .title(format!(" {}{} ", ic.evaluation, m.evaluations))
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(border_style);

        let inner = block.inner(area);
        frame.render_widget(block, area);
        draw_empty_state(frame, inner, &[], &[]);
        return;
    };

    // Safety: current_category() returned Some above, which guarantees current_course() is Some.
    let Some(course) = app.current_course() else {
        return;
    };
    let passing_grade = course.passing_grade;

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(area);

    // Header with category info
    let avg = category
        .average_grade()
        .map(|g| format!("{:.1}", g))
        .unwrap_or_else(|| "-".to_string());

    let avg_color = if category.meets_minimum() == Some(false) {
        t.status_override
    } else {
        match category.is_passing(passing_grade) {
            Some(true) => t.status_pass,
            Some(false) => t.status_fail,
            None => t.text_muted,
        }
    };

    // Compute grade result to check for eval violations in this category
    let grade_result = course.compute_grade();
    let eval_violation = selected_cat_idx.and_then(|ci| {
        grade_result
            .eval_violations
            .iter()
            .find(|ev| ev.category_idx == ci && !ev.failing_indices.is_empty())
    });

    let drop_hint = if category.rules.drop_lowest > 0 {
        format!("(-{})", category.rules.drop_lowest)
    } else {
        String::new()
    };

    // Eval weight validation hint (only for weighted-evaluations categories)
    let eval_weight_hint = if category.rules.weighted_evaluations {
        let total = category.total_eval_weight();
        if (total - 100.0).abs() < 0.01 {
            Some((" · W:100%".to_string(), t.status_pass))
        } else {
            let color = if total < 100.0 {
                t.status_warn
            } else {
                t.status_fail
            };
            Some((format!(" · W:{:.0}%", total), color))
        }
    } else {
        None
    };

    let mut header_spans = vec![
        Span::styled(format!("{}: ", m.avg), Style::default().fg(t.text_muted)),
        Span::styled(avg, Style::default().fg(avg_color)),
        Span::styled(
            format!(
                " · {}/{}{}",
                category.graded_count(),
                category.evaluations.len(),
                if drop_hint.is_empty() {
                    String::new()
                } else {
                    format!(" {}", drop_hint)
                }
            ),
            Style::default().fg(t.text_muted),
        ),
    ];
    if let Some((hint_text, hint_color)) = eval_weight_hint {
        header_spans.push(Span::styled(hint_text, Style::default().fg(hint_color)));
    }

    let header_title = if let Some(ev) = &eval_violation {
        format!(
            " {} ({:.0}%) · {}≥{:.0} ",
            ev.category_name, category.weight, m.eval_below_min, ev.required
        )
    } else {
        format!(" {} ({:.0}%) ", category.name, category.weight)
    };
    let header_text = Line::from(header_spans);

    let header = Paragraph::new(header_text).block(
        Block::default()
            .title(header_title)
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(border_style),
    );
    frame.render_widget(header, chunks[0]);

    // Precompute dropped indices and below-minimum indices
    let dropped_indices = category.dropped_indices();
    let below_min_indices = category.evals_below_minimum().unwrap_or_default();

    // Check if any evaluation has a status indicator (dropped or below min)
    let has_status = !dropped_indices.is_empty() || !below_min_indices.is_empty();

    // Check if this category uses individually weighted evaluations
    let has_eval_weights = category.rules.weighted_evaluations;

    // Auto-compact status text when the panel is narrow
    let panel_inner_w = area.width.saturating_sub(2) as usize;
    let narrow_evals = panel_inner_w < 40;

    // Evaluations table — add Weight and/or Status columns when needed
    let mut header_names: Vec<&str> = vec!["#", m.name, m.grade];
    if has_eval_weights {
        header_names.push("%");
    }
    if has_status {
        header_names.push("");
    }
    let header_cells: Vec<Cell> = header_names
        .into_iter()
        .map(|h| Cell::from(h).style(Style::default().add_modifier(Modifier::BOLD)))
        .collect();
    let header_row = Row::new(header_cells).height(1);

    let rows: Vec<Row> = category
        .evaluations
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let is_selected = app.selected_evaluation == Some(i) && is_focused;
            // Zebra-striping: odd rows get a subtle background tint so the
            // table is easy to scan when there are many evaluations.
            // Selection always wins to keep the active row obvious.
            let style = if is_selected {
                Style::default()
                    .bg(t.highlight_bg)
                    .add_modifier(Modifier::BOLD)
            } else if i % 2 == 1 {
                Style::default().bg(t.zebra_bg)
            } else {
                Style::default()
            };

            let is_dropped = dropped_indices.contains(&i);
            let is_below_min = below_min_indices.contains(&i);

            let grade_str = e
                .grade
                .map(|g| format!("{:.0}", g))
                .unwrap_or_else(|| "-".to_string());

            let grade_style = if is_dropped {
                Style::default().fg(t.text_muted)
            } else if is_below_min {
                Style::default().fg(t.status_override)
            } else {
                match e.grade {
                    Some(g) if course.is_passing_grade(g) => Style::default().fg(t.status_pass),
                    Some(_) => Style::default().fg(t.status_fail),
                    None => Style::default().fg(t.text_muted),
                }
            };

            // Status indicator — icon-only when panel is narrow
            let status = if is_dropped {
                if narrow_evals {
                    ic.dropped.to_string()
                } else {
                    format!("({}{})", ic.dropped, m.dropped)
                }
            } else if is_below_min {
                if narrow_evals {
                    ic.below_min.to_string()
                } else {
                    format!("({}{})", ic.below_min, m.eval_below_min)
                }
            } else {
                String::new()
            };
            let status_style = if is_dropped {
                Style::default().fg(t.text_muted)
            } else {
                Style::default().fg(t.status_override)
            };

            let mut cells = vec![
                Cell::from(format!("{}", i + 1)),
                Cell::from(e.name.as_str()),
                Cell::from(grade_str).style(grade_style),
            ];
            if has_eval_weights {
                let weight_str = e
                    .weight
                    .map(|w| format!("{:.0}%", w))
                    .unwrap_or_else(|| "-".to_string());
                cells.push(Cell::from(weight_str).style(Style::default().fg(t.text_muted)));
            }
            if has_status {
                cells.push(Cell::from(status).style(status_style));
            }
            Row::new(cells).style(style)
        })
        .collect();

    // When the clipboard holds a yanked evaluation, surface it in the panel
    // title so the user knows what `p` would paste without having to remember.
    let title = if let Some((clip_name, _, _)) = &app.clipboard_evaluation {
        let max_chars = 18usize;
        let chars: Vec<char> = clip_name.chars().collect();
        let (shown, ellipsis) = if chars.len() > max_chars {
            (chars[..max_chars].iter().collect::<String>(), "\u{2026}")
        } else {
            (clip_name.clone(), "")
        };
        format!(
            " {}{} ({}) [y: {}{}] ",
            ic.evaluation,
            m.evaluations,
            category.evaluations.len(),
            shown,
            ellipsis,
        )
    } else {
        format!(
            " {}{} ({}) ",
            ic.evaluation,
            m.evaluations,
            category.evaluations.len()
        )
    };
    // The name column is as wide as the longest name, not the whole panel:
    // stretched, it pushed each grade to the far edge, away from its name.
    let name_w = category
        .evaluations
        .iter()
        .map(|e| e.name.chars().count())
        .chain(std::iter::once(m.name.chars().count()))
        .max()
        .unwrap_or(0)
        .clamp(6, 40) as u16
        + 2;
    let mut col_widths: Vec<Constraint> = vec![
        Constraint::Length(3),
        Constraint::Length(name_w),
        Constraint::Length(5),
    ];
    if has_eval_weights {
        col_widths.push(Constraint::Length(5));
    }
    if has_status {
        let status_w = if narrow_evals { 3 } else { 10 };
        col_widths.push(Constraint::Min(status_w));
    }
    // Takes up the slack so the columns above keep their widths.
    col_widths.push(Constraint::Min(0));
    let table = Table::new(rows, col_widths).header(header_row).block(
        Block::default()
            .title(title)
            .borders(Borders::ALL)
            .border_type(t.border_type)
            .border_style(border_style),
    );

    if category.evaluations.is_empty() {
        frame.render_widget(table, chunks[1]);
        let keys: &[(&str, &str)] = match app.focus {
            Focus::Evaluations => &[("n", m.new_eval), ("Ctrl+N", m.bulk_add)],
            Focus::Categories => &[("l", m.evaluations)],
            Focus::Courses => &[],
        };
        // Below the borders and the header row.
        let inner = chunks[1].inner(Margin::new(1, 2));
        draw_empty_state(frame, inner, &[m.empty_evaluations], keys);
        return;
    }

    // Stateful rendering keeps the selected evaluation inside the viewport
    // when there are more rows than the panel can show. The per-row styles
    // above still own the highlight look; the state only tracks the offset.
    let mut table_state = TableState::default().with_selected(app.selected_evaluation);
    frame.render_stateful_widget(table, chunks[1], &mut table_state);
    // The header row and the two borders are not scrollable content, so they
    // leave the viewport when the scrollbar sizes its thumb.
    draw_scrollbar(
        frame,
        chunks[1],
        category.evaluations.len(),
        chunks[1].height.saturating_sub(3) as usize,
        table_state.offset(),
    );
}

// =============================================================================
// Virtual Global Category Panel
// =============================================================================

/// Render the evaluations panel when the virtual "Global" category is selected.
/// Shows the global exam grade (or a prompt to enter it), the needed grade,
/// and the result after the global exam if a grade has been entered.
fn draw_virtual_global_panel(frame: &mut Frame, app: &App, area: Rect) {
    let m = app.messages();
    let t = theme();
    let ic = icons(app.use_nerd_fonts);
    let is_focused = app.focus == Focus::Evaluations;
    let border_style = focused_border_style(is_focused);

    let Some(course) = app.current_course() else {
        return;
    };

    let grade_result = course.compute_grade();

    // Build content lines
    let mut lines: Vec<Line> = Vec::new();

    // 1. Global exam grade (or hint to enter it)
    match course.global_exam_grade {
        Some(g) => {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{}: ", m.global_grade),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("{:.1}", g), Style::default().fg(t.status_info)),
            ]));
        }
        None => {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{}: ", m.global_grade),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled("-", Style::default().fg(t.text_muted)),
            ]));
        }
    }

    lines.push(Line::from(""));

    // 2. Needed grade in global
    let needed = course.needed_global_grade();
    match needed.status {
        NeededGradeStatus::Warning => {
            if let Some(v) = needed.value {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{}: ", m.global_needed),
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(
                        format!("{:.0}", v.ceil()),
                        Style::default().fg(t.status_override),
                    ),
                ]));
            }
        }
        NeededGradeStatus::Failure => {
            let hint = if let Some(v) = needed.value {
                if v > MAX_GRADE {
                    format!("{} ({})", v.ceil() as i32, m.need_grade_impossible)
                } else {
                    m.cannot_pass.to_string()
                }
            } else {
                m.cannot_pass.to_string()
            };
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{}: ", m.global_needed),
                    Style::default().add_modifier(Modifier::BOLD),
                ),
                Span::styled(hint, Style::default().fg(t.status_fail)),
            ]));
        }
        NeededGradeStatus::Success => {
            if course.global_exam_grade.is_some() {
                // Already took global and passed
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("{}: ", m.global_result),
                        Style::default().add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(m.passed, Style::default().fg(t.status_pass)),
                ]));
            }
        }
        NeededGradeStatus::Info | NeededGradeStatus::GlobalOnly => {}
    }

    // 3. Result after global (when grade has been entered)
    if let Some(after) = grade_result.grade_after_global {
        let rounded = crate::model::Course::round_grade(after);
        let (status_text, status_color) = if course.is_passing_grade(after) {
            (m.passed, t.status_pass)
        } else {
            (m.failed, t.status_fail)
        };
        lines.push(Line::from(""));
        lines.push(Line::from(vec![
            Span::styled(
                format!("{}: ", m.global_result),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!("{} -> {:.0} ({})", fmt_grade(after), rounded, status_text),
                Style::default().fg(status_color),
            ),
        ]));
    }

    // 4. Policy info
    lines.push(Line::from(""));
    let policy_desc = match &course.global_policy {
        GlobalExamPolicy::Weighted {
            semester_weight,
            global_weight,
        } => format!(
            "NF = NP * {:.0}% + CG * {:.0}%",
            semester_weight * 100.0,
            global_weight * 100.0
        ),
        GlobalExamPolicy::ReplacesWorstGrade => m.global_policy_replaces.to_string(),
        GlobalExamPolicy::None => String::new(),
    };
    if !policy_desc.is_empty() {
        lines.push(Line::from(vec![Span::styled(
            policy_desc,
            Style::default().fg(t.text_muted),
        )]));
    }

    // 5. Enter hint
    lines.push(Line::from(""));
    lines.push(Line::from(vec![Span::styled(
        m.global_enter_hint,
        Style::default().fg(t.text_muted),
    )]));

    let title = format!(" {}{} ", ic.evaluation, m.global_exam);
    let block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(t.border_type)
        .border_style(border_style);
    let paragraph = Paragraph::new(lines)
        .block(block)
        .alignment(Alignment::Left)
        .wrap(Wrap { trim: true });
    frame.render_widget(paragraph, area);
}

// =============================================================================
// Footer
// =============================================================================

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
            Focus::Categories => styled_keybindings(
                &[
                    ("q", m.quit),
                    ("a", m.attendance_open),
                    ("n", m.new_category),
                    ("Enter", m.edit),
                    ("d", m.delete),
                    ("/", m.search_title),
                    ("?", m.help_open),
                ],
                t,
                available_width,
            ),
            Focus::Evaluations => styled_keybindings(
                &[
                    ("q", m.quit),
                    ("n", m.new_eval),
                    ("Enter", m.edit),
                    ("s", simulate),
                    ("d", m.delete),
                    ("y", m.yank),
                    ("p", m.paste),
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
