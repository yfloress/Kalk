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

//! The KALK wordmark, and the light that crosses it.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::theme::theme;

const ART: &str = r#" ___  __    ________  ___       ___  __
|\  \|\  \ |\   __  \|\  \     |\  \|\  \
\ \  \/  /|\ \  \|\  \ \  \    \ \  \/  /|_
 \ \   ___  \ \   __  \ \  \    \ \   ___  \
  \ \  \\ \  \ \  \ \  \ \  \____\ \  \\ \  \
   \ \__\\ \__\ \__\ \__\ \_______\ \__\\ \__\
    \|__| \|__|\|__|\|__|\|_______|\|__| \|__|"#;

pub(super) const WORDMARK_WIDTH: u16 = 46;
pub(super) const WORDMARK_HEIGHT: u16 = 7;

/// Half the width of the light, in columns.
const GLOW: f64 = 7.0;

/// Draw the wordmark centred in `area`, or nothing when it does not fit.
/// `shine` is how far the light has travelled, from 0 to 1.
pub(super) fn draw_wordmark(frame: &mut Frame, area: Rect, shine: Option<f64>) {
    if area.width < WORDMARK_WIDTH || area.height < WORDMARK_HEIGHT {
        return;
    }
    // Centred as one block: centring each line on its own would shift them
    // apart and break the diagonals, since they are not equally long.
    let target = Rect::new(
        area.x + (area.width - WORDMARK_WIDTH) / 2,
        area.y + (area.height - WORDMARK_HEIGHT) / 2,
        WORDMARK_WIDTH,
        WORDMARK_HEIGHT,
    );
    let lines: Vec<Line> = ART
        .lines()
        .enumerate()
        .map(|(y, row)| {
            row.chars()
                .enumerate()
                .map(|(x, c)| {
                    let color = color_at(x as f64, y as f64, shine);
                    Span::styled(c.to_string(), Style::default().fg(color))
                })
                .collect()
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), target);
}

fn color_at(x: f64, y: f64, shine: Option<f64>) -> Color {
    let t = theme();
    let tint = blend(
        t.status_pass,
        t.footer_key,
        x / f64::from(WORDMARK_WIDTH - 1),
    );
    // Dimmed at rest: it is a backdrop, and the light needs contrast to show.
    let ink = blend(tint, t.shadow_bg, 0.45);
    let Some(shine) = shine else {
        return ink;
    };
    // The light leans like the letters, and starts and ends out of sight.
    let slant = f64::from(WORDMARK_HEIGHT);
    let travel = f64::from(WORDMARK_WIDTH) + slant + 2.0 * GLOW;
    let distance = (x + slant - y - (shine * travel - GLOW)).abs();
    blend(ink, t.text_primary, (1.0 - distance / GLOW).max(0.0))
}

/// Mix two RGB colours. Indexed ones cannot be mixed: the nearer one is used.
fn blend(from: Color, to: Color, amount: f64) -> Color {
    let (Color::Rgb(r1, g1, b1), Color::Rgb(r2, g2, b2)) = (from, to) else {
        return if amount < 0.5 { from } else { to };
    };
    let mix = |a: u8, b: u8| (f64::from(a) + (f64::from(b) - f64::from(a)) * amount).round() as u8;
    Color::Rgb(mix(r1, r2), mix(g1, g2), mix(b1, b2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_declared_size_matches_the_art() {
        let width = ART.lines().map(|l| l.chars().count()).max().unwrap();
        assert_eq!(width, usize::from(WORDMARK_WIDTH));
        assert_eq!(ART.lines().count(), usize::from(WORDMARK_HEIGHT));
    }

    #[test]
    fn the_light_enters_and_leaves_without_a_jump() {
        for x in 0..WORDMARK_WIDTH {
            for y in 0..WORDMARK_HEIGHT {
                let (x, y) = (f64::from(x), f64::from(y));
                for end in [0.0, 1.0] {
                    assert_eq!(color_at(x, y, Some(end)), color_at(x, y, None), "{x},{y}");
                }
            }
        }
        assert_ne!(color_at(23.0, 3.0, Some(0.5)), color_at(23.0, 3.0, None));
    }

    #[test]
    fn colours_blend_only_when_they_are_rgb() {
        let (black, white) = (Color::Rgb(0, 0, 0), Color::Rgb(200, 100, 50));
        assert_eq!(blend(black, white, 0.5), Color::Rgb(100, 50, 25));
        let (a, b) = (Color::Indexed(1), Color::Indexed(2));
        assert_eq!((blend(a, b, 0.2), blend(a, b, 0.8)), (a, b));
    }
}
