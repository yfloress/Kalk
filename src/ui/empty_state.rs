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

//! What a panel shows before it has anything to show: the outline of what
//! will go there, and the keys that fill it.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use super::keyhints::styled_keybindings;
use super::theme::theme;

/// Panel height from which there is room for the outline over the message.
const OUTLINE_MIN_HEIGHT: u16 = 14;
/// Rows of the outline: how much of the width the name and the value take.
const OUTLINE: [(u16, u16); 4] = [(60, 12), (42, 12), (52, 12), (34, 12)];

/// Fill the inside of an empty panel. The first of `message` stands out; no
/// message at all leaves only the outline, for a panel that has to wait for
/// another one to be filled.
pub(super) fn draw_empty_state(
    frame: &mut Frame,
    area: Rect,
    message: &[&str],
    keys: &[(&str, &str)],
) {
    if area.height >= OUTLINE_MIN_HEIGHT {
        draw_outline(frame, area);
    }

    let t = theme();
    let mut lines: Vec<Line> = message
        .iter()
        .enumerate()
        .map(|(i, text)| {
            let style = if i == 0 {
                Style::default()
                    .fg(t.text_primary)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(t.text_muted)
            };
            Line::styled(*text, style)
        })
        .collect();
    if !keys.is_empty() {
        lines.push(Line::default());
        // Side by side when they fit with their labels, stacked when not.
        let row = styled_keybindings(keys, t, u16::MAX);
        if row.width() <= usize::from(area.width) {
            lines.push(row);
        } else {
            lines.extend(
                keys.iter()
                    .map(|&key| styled_keybindings(&[key], t, area.width)),
            );
        }
    }

    let paragraph = Paragraph::new(lines).centered().wrap(Wrap { trim: true });
    let rows = (paragraph.line_count(area.width) as u16).min(area.height);
    let [_, middle, _] = Layout::vertical([
        Constraint::Fill(1),
        Constraint::Length(rows),
        Constraint::Fill(1),
    ])
    .areas(area);
    frame.render_widget(paragraph, middle);
}

/// Faint bars where the first rows of the panel will be.
fn draw_outline(frame: &mut Frame, area: Rect) {
    let bar = Style::default().bg(theme().zebra_bg);
    // One column of margin, and one between the name and the value.
    let width = area.width.saturating_sub(3);
    for (i, (name, value)) in OUTLINE.into_iter().enumerate() {
        let cells = |percent: u16| " ".repeat(usize::from((width * percent / 100).max(2)));
        let line = Line::from(vec![
            Span::raw(" "),
            Span::styled(cells(name), bar),
            Span::raw(" "),
            Span::styled(cells(value), bar),
        ]);
        let row = Rect {
            y: area.y + 2 * i as u16,
            height: 1,
            ..area
        };
        frame.render_widget(line, row.intersection(area));
    }
}
