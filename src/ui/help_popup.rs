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

//! The `?` cheat-sheet overlay: every shortcut, grouped by purpose.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Clear, Paragraph},
};

use crate::app::App;
use crate::i18n::Messages;

use super::helpers::draw_scrollbar;
use super::keyhints::render_hint;
use super::surfaces::popup_block;
use super::theme::theme;

/// Render the global keyboard cheat-sheet overlay.
pub fn draw_help_popup(frame: &mut Frame, app: &App) {
    let m = app.messages();
    let area = popup_area(frame.area());
    let block = popup_block(format!(" {} ", m.help_title));
    let [body, hint] = split(block.inner(area));
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);

    let lines = help_lines(m);
    let rows = lines.len();
    let scroll = app.help_scroll.min(max_scroll(rows, body));
    frame.render_widget(Paragraph::new(lines).scroll((scroll, 0)), body);
    // On the popup's own border, clear of its corners.
    let track = Rect::new(area.x, body.y, area.width, body.height);
    draw_scrollbar(frame, track, rows, body.height.into(), scroll.into());

    let close = ("Esc/Enter/?", m.help_close_hint);
    if max_scroll(rows, body) > 0 {
        render_hint(frame, &[("j/k", m.help_move_updown), close], hint);
    } else {
        render_hint(frame, &[close], hint);
    }
}

/// Last scroll offset that still fills the overlay on a terminal this size.
pub(crate) fn help_max_scroll(app: &App, width: u16, height: u16) -> u16 {
    let area = popup_area(Rect::new(0, 0, width, height));
    let [body, _] = split(popup_block("").inner(area));
    max_scroll(help_lines(app.messages()).len(), body)
}

fn max_scroll(rows: usize, body: Rect) -> u16 {
    rows.saturating_sub(body.height.into()) as u16
}

fn popup_area(term: Rect) -> Rect {
    let width = 62u16.min(term.width.saturating_sub(2));
    let height = 45u16.min(term.height.saturating_sub(2));
    Rect::new(
        term.width.saturating_sub(width) / 2,
        term.height.saturating_sub(height) / 2,
        width,
        height,
    )
}

/// The body, and the hint line under it.
fn split(inner: Rect) -> [Rect; 2] {
    Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner)
}

/// Every shortcut, grouped by purpose so the user can scan instead of read
/// top-down.
fn help_lines(m: &Messages) -> Vec<Line<'static>> {
    let t = theme();
    let key_style = Style::default()
        .fg(t.footer_key)
        .add_modifier(Modifier::BOLD);
    let desc_style = Style::default().fg(t.text_primary);
    let group_style = Style::default()
        .fg(t.status_info)
        .add_modifier(Modifier::BOLD);

    let row = |key: &str, desc: &str| -> Line<'static> {
        Line::from(vec![
            Span::styled(format!("  {:<12} ", key), key_style),
            Span::styled(desc.to_string(), desc_style),
        ])
    };
    let group =
        |title: &str| -> Line<'static> { Line::from(Span::styled(title.to_string(), group_style)) };
    let blank = || Line::from("");

    let undo_redo = format!("{} / {}", m.undo, m.redo);
    let copy_paste = format!("{} / {}", m.yank, m.paste);

    vec![
        group(m.help_group_global),
        row("q", m.quit),
        row("?", m.help_open),
        row("/", m.search_open),
        row("Esc", m.help_close_popup),
        blank(),
        group(m.semesters),
        row("h", m.home_open),
        row("l / Enter", m.semester_open),
        row("n / r / d", m.semester_manage),
        row("J / K", m.semester_move),
        row("e / i", m.backup_manage),
        blank(),
        group(m.help_group_navigation),
        row("k / j  ↑/↓", m.help_move_updown),
        row("h / l  ←/→", m.help_focus_lr),
        row("h", m.home_open),
        row("Tab", m.help_cycle_focus),
        row("PgUp / PgDn", m.help_jump_category),
        row("Home / End", m.jump_first_last),
        blank(),
        group(m.help_group_editing),
        row("n", m.help_new_generic),
        row("c", m.new_category),
        row("Enter", m.help_edit_selected),
        row("0-9", m.help_quick_grade),
        row("d", m.help_delete_selected),
        row("Ctrl+N", m.bulk_add),
        row("Ctrl+Z / Y", &undo_redo),
        blank(),
        group(m.help_group_actions),
        row("g", m.enter_global),
        row("a", m.attendance_open),
        row("t", m.save_as_template),
        row("b", m.balance),
        row("y / p", &copy_paste),
        row("s", m.simulation_start),
        row("e", m.share_course),
        blank(),
        group(m.help_group_view),
        row("S", m.settings),
        row("L", m.change_language),
    ]
}
