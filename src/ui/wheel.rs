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

//! A list on the edge of a disc: the selected item stays in the middle and
//! turning the disc brings the others to it.
//!
//! The disc has no ends, so the first item follows the last one; a labelled
//! rule marks where the list starts.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

use super::helpers::truncate;
use super::theme::{blend, theme};

/// How far the edge of the disc bulges, in columns.
const BULGE: f64 = 4.0;
/// Columns the edge and its bulge take from the text.
pub(super) const WHEEL_CHROME: u16 = BULGE as u16 + 3;
/// Rows from one item to the next, as many as the panel affords.
const STEP: std::ops::RangeInclusive<u16> = 2..=4;

/// Bits of the braille dots, by row and column.
const BRAILLE: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];

pub(super) struct WheelItem {
    pub name: String,
    /// Shown after the name.
    pub value: String,
    /// Shown under the name while the item is selected.
    pub detail: String,
    /// Colour of the value.
    pub color: Color,
}

/// Steps from `from` to `to` the short way around `len` items. With fewer than
/// three there is no around: the order alone decides.
pub(super) fn distance(from: usize, to: usize, len: usize) -> isize {
    let straight = to as isize - from as isize;
    if len < 3 {
        return straight;
    }
    let len = len as isize;
    let forward = straight.rem_euclid(len);
    if forward > len / 2 {
        forward - len
    } else {
        forward
    }
}

/// The colour of item `index` on the edge. The last one never repeats that of
/// the first, which it touches.
fn identity(index: usize, len: usize) -> Color {
    let colors = theme().identity;
    let wraps = index > 0 && index + 1 == len && index.is_multiple_of(colors.len());
    colors[(index + usize::from(wraps)) % colors.len()]
}

/// Draw `items` with `selected` in the middle of `area`. `turn` is how many
/// items the disc still has to turn to get there, and `start` the word for
/// where the list starts.
pub(super) fn draw_wheel(
    frame: &mut Frame,
    items: &[WheelItem],
    selected: usize,
    turn: f64,
    focused: bool,
    start: &str,
    area: Rect,
) {
    if area.width <= WHEEL_CHROME || area.height == 0 {
        return;
    }
    let disc = Disc::new(area, items.len());
    disc.draw_edge(frame);

    for (i, item) in items.iter().enumerate() {
        let offset = distance(selected, i, items.len()) as f64 + turn;
        let is_selected = i == selected;
        // The selected item takes one more row, which opens as it arrives.
        let row = (offset * disc.step + offset.clamp(0.0, 1.0)).round() as i32;

        let mark = identity(i, items.len());
        disc.draw_item(frame, item, mark, row, is_selected, focused);
        if is_selected && offset.abs() < 0.5 {
            disc.draw_detail(frame, item, row + 1, focused);
        }
        if i == 0 && items.len() > 2 {
            disc.draw_start(frame, start, row - 1);
        }
    }
}

/// The disc's geometry. Rows count from the middle one.
struct Disc {
    area: Rect,
    middle: i32,
    step: f64,
    /// Rows from the middle to where the edge meets the panel's side.
    reach: f64,
}

impl Disc {
    fn new(area: Rect, items: usize) -> Self {
        let count = u16::try_from(items).unwrap_or(u16::MAX).max(1);
        let step = (area.height / count.saturating_add(1)).clamp(*STEP.start(), *STEP.end());
        // Just past the last item on each side, so the curve is that of the
        // list and not of the panel.
        let around = f64::from(count / 2) + 1.0;
        let reach = (around * f64::from(step) + 1.0).min(f64::from(area.height) / 2.0);
        Self {
            area,
            middle: i32::from(area.height.saturating_sub(1)) / 2,
            step: f64::from(step),
            reach,
        }
    }

    /// The part of `row` right of the edge, or `None` off the panel.
    fn row(&self, row: i32) -> Option<Rect> {
        let y = u16::try_from(self.middle + row).ok()?;
        if y >= self.area.height {
            return None;
        }
        let indent = self.indent(row);
        Some(Rect {
            x: self.area.x + indent,
            y: self.area.y + y,
            width: self.area.width.saturating_sub(indent),
            height: 1,
        })
    }

    /// How far `row` is from the middle, from 0 to 1.
    fn depth(&self, row: i32) -> f64 {
        (f64::from(row).abs() / self.reach).min(1.0)
    }

    /// Columns from the panel's side to the edge, `rows` from the middle.
    fn edge(&self, rows: f64) -> f64 {
        BULGE * (1.0 - (rows / self.reach).powi(2)).max(0.0).sqrt()
    }

    fn indent(&self, row: i32) -> u16 {
        self.edge(f64::from(row)).round() as u16
    }

    /// Fade `color` with the distance: the far side of the disc is dimmer.
    fn fade(&self, color: Color, row: i32) -> Color {
        blend(color, theme().popup_separator, self.depth(row) * 0.8)
    }

    /// Draw the edge in braille, whose 2x4 dots per cell bend smoothly where
    /// whole characters would break into steps.
    fn draw_edge(&self, frame: &mut Frame) {
        let style = Style::default().fg(theme().border_unfocused);
        // Half a cell in, under the middle of the marks.
        let dot = |sub_row: i32| {
            let rows = (f64::from(sub_row) - 1.5) / 4.0;
            ((self.edge(rows) + 0.25) * 2.0).round() as i32
        };
        for row in -self.middle..i32::from(self.area.height) - self.middle {
            if f64::from(row).abs() >= self.reach {
                continue;
            }
            let mut cells = [0u8; BULGE as usize + 2];
            for line in 0..4 {
                let sub_row = row * 4 + line;
                // Every dot up to the next line's, so the curve has no holes
                // where it runs flat.
                let (here, next) = (dot(sub_row), dot(sub_row + 1));
                let last = if next > here { next - 1 } else { here };
                let first = if next < here { next + 1 } else { here };
                for x in first..=last {
                    if let Some(cell) = cells.get_mut(x as usize / 2) {
                        *cell |= BRAILLE[line as usize][x as usize % 2];
                    }
                }
            }
            let y = self.area.y + (self.middle + row) as u16;
            for (x, dots) in cells.into_iter().enumerate().filter(|(_, dots)| *dots > 0) {
                let symbol = char::from_u32(0x2800 + u32::from(dots)).unwrap_or(' ');
                let cell = Rect::new(self.area.x + x as u16, y, 1, 1).intersection(self.area);
                frame.render_widget(Span::styled(symbol.to_string(), style), cell);
            }
        }
    }

    fn draw_item(
        &self,
        frame: &mut Frame,
        item: &WheelItem,
        mark_color: Color,
        row: i32,
        selected: bool,
        focused: bool,
    ) {
        let t = theme();
        let Some(rect) = self.row(row) else { return };
        let mark = if selected { "\u{25c9}" } else { "\u{25cf}" };
        frame.render_widget(
            Span::styled(mark, Style::default().fg(mark_color)),
            Rect { width: 1, ..rect },
        );

        let text = after_edge(rect);
        let value = if selected { "" } else { item.value.as_str() };
        let value_width = value.chars().count();
        let room = usize::from(text.width).saturating_sub(value_width + 2);
        let mut name = Style::default().fg(self.fade(t.text_primary, row));
        if selected {
            name = name.add_modifier(Modifier::BOLD);
        }
        let line = Line::from(vec![
            Span::raw(" "),
            Span::styled(truncate(&item.name, room), name),
            Span::raw(" "),
            Span::styled(
                value.to_string(),
                Style::default().fg(self.fade(item.color, row)),
            ),
        ]);
        frame.render_widget(line.style(card(selected && focused)), text);
    }

    fn draw_detail(&self, frame: &mut Frame, item: &WheelItem, row: i32, focused: bool) {
        let Some(rect) = self.row(row) else { return };
        // Lined up with the name above, whatever the edge does here.
        let text = after_edge(self.row(row - 1).unwrap_or(rect));
        let line = Line::from(vec![
            Span::styled(
                format!(" {}", item.value),
                Style::default().fg(item.color).add_modifier(Modifier::BOLD),
            ),
            Span::styled(
                format!(" {}", item.detail),
                Style::default().fg(theme().muted_on(focused)),
            ),
        ]);
        frame.render_widget(line.style(card(focused)), Rect { y: rect.y, ..text });
    }

    /// A rule across the disc, right before the first item.
    fn draw_start(&self, frame: &mut Frame, label: &str, row: i32) {
        let Some(rect) = self.row(row) else { return };
        let t = theme();
        let text = after_edge(rect);
        let rule = Style::default().fg(t.border_unfocused);
        let before = "\u{2500}\u{2500} ";
        let used = before.chars().count() + label.chars().count() + 1;
        let rest = usize::from(text.width).saturating_sub(used + 1);
        let line = Line::from(vec![
            Span::styled(before, rule),
            Span::styled(label.to_string(), Style::default().fg(t.text_secondary)),
            Span::raw(" "),
            Span::styled("\u{2500}".repeat(rest), rule),
        ]);
        frame.render_widget(line, text);
    }
}

fn card(filled: bool) -> Style {
    if filled {
        Style::default().bg(theme().highlight_bg)
    } else {
        Style::default()
    }
}

fn after_edge(row: Rect) -> Rect {
    let edge = 2.min(row.width);
    Rect {
        x: row.x + edge,
        width: row.width - edge,
        ..row
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn rows(count: usize, selected: usize, turn: f64, width: u16, height: u16) -> Vec<String> {
        let items: Vec<WheelItem> = (0..count)
            .map(|i| WheelItem {
                name: format!("Item{i}"),
                value: format!("{}", 40 + i),
                detail: "detail".to_string(),
                color: Color::Reset,
            })
            .collect();
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        terminal
            .draw(|frame| draw_wheel(frame, &items, selected, turn, true, "start", frame.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    fn row_of(rows: &[String], text: &str) -> usize {
        rows.iter().position(|row| row.contains(text)).unwrap()
    }

    #[test]
    fn distance_takes_the_short_way_around() {
        assert_eq!(distance(0, 1, 5), 1);
        assert_eq!(distance(0, 4, 5), -1);
        assert_eq!(distance(4, 0, 5), 1);
        assert_eq!(distance(1, 1, 5), 0);
        // Two items have an order, not a circle.
        assert_eq!(distance(0, 1, 2), 1);
        assert_eq!(distance(1, 0, 2), -1);
    }

    #[test]
    fn the_selected_item_is_in_the_middle_with_the_rest_around() {
        for selected in 0..5 {
            let rows = rows(5, selected, 0.0, 24, 21);
            assert_eq!(row_of(&rows, &format!("Item{selected}")), 10);
            assert!(rows[11].contains("detail"));
            let shown = rows.iter().filter(|row| row.contains("Item")).count();
            assert_eq!(shown, 5);
            let above = rows[..10].iter().filter(|r| r.contains("Item")).count();
            assert_eq!(above, 2);
        }
    }

    #[test]
    fn the_start_is_labelled_right_before_the_first_item() {
        for selected in 0..5 {
            let rows = rows(5, selected, 0.0, 24, 21);
            assert_eq!(row_of(&rows, "start") + 1, row_of(&rows, "Item0"));
        }
        // Two items are in plain order, with nothing to mark.
        let pair = rows(2, 1, 0.0, 24, 21);
        assert!(!pair.concat().contains("start"));
    }

    #[test]
    fn neighbours_never_share_a_colour() {
        for len in 2..40 {
            for i in 0..len {
                assert_ne!(identity(i, len), identity((i + 1) % len, len), "{i}/{len}");
            }
        }
    }

    #[test]
    fn the_edge_has_no_gaps() {
        let rows = rows(5, 0, 0.0, 24, 21);
        let edge = |row: &String| {
            row.chars()
                .any(|c| ('\u{2801}'..='\u{28ff}').contains(&c) || "●◉".contains(c))
        };
        let first = rows.iter().position(edge).unwrap();
        let last = rows.iter().rposition(edge).unwrap();
        assert!(rows[first..=last].iter().all(edge));
    }

    #[test]
    fn turning_brings_the_next_item_up_to_the_middle() {
        let starting = rows(5, 1, 1.0, 24, 21);
        let halfway = rows(5, 1, 0.5, 24, 21);
        let done = rows(5, 1, 0.0, 24, 21);
        let at = |rows: &[String]| row_of(rows, "Item1");
        assert!(at(&starting) > at(&halfway) && at(&halfway) > at(&done));
        assert_eq!(at(&done), 10);
    }

    #[test]
    fn it_survives_any_size_and_count() {
        for count in 0..6 {
            for width in [0, 1, 7, 8, 30] {
                for height in [0, 1, 2, 5, 40] {
                    if width > 0 && height > 0 {
                        rows(count, 0, 0.3, width, height);
                    }
                }
            }
        }
    }
}
