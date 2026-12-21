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

//! Kalk's owl, perched on the grade scale and wearing the course's mood.
//!
//! It only echoes what the summary already says in words and colour, so it is
//! the first thing to go when room is short.

use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::Paragraph,
};

use super::theme::theme;
use crate::model::{Course, Effort, PathToPass};

pub(super) const OWL_WIDTH: u16 = 5;
pub(super) const OWL_HEIGHT: u16 = 3;

/// How a course is going, as a face.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Mood {
    /// Asleep until there is a grade to have an opinion about.
    Asleep,
    Calm,
    Raised,
    Alarmed,
    Happy,
    Lost,
}

impl Mood {
    pub(super) fn of(course: &Course, path: &PathToPass) -> Self {
        match path {
            _ if !course.has_any_grade() => Self::Asleep,
            PathToPass::NoEvaluations => Self::Asleep,
            PathToPass::Secured => Self::Happy,
            PathToPass::Reachable { effort, .. } => match effort {
                Effort::OnTrack => Self::Calm,
                Effort::Demanding => Self::Raised,
                Effort::Steep => Self::Alarmed,
            },
            PathToPass::GlobalExam { .. } => Self::Alarmed,
            PathToPass::OutOfReach => Self::Lost,
        }
    }

    fn eyes(self) -> [&'static str; 2] {
        match self {
            Self::Asleep => ["-", "-"],
            Self::Calm => ["o", "o"],
            Self::Raised => ["O", "o"],
            Self::Alarmed => ["O", "O"],
            Self::Happy => ["^", "^"],
            Self::Lost => ["x", "x"],
        }
    }

    /// The face alone, [`OWL_WIDTH`] columns wide, with eyes in `color`.
    pub(super) fn face(self, color: Color) -> [Span<'static>; 5] {
        let t = theme();
        let feathers = Style::default().fg(t.footer_key);
        let eye = Style::default().fg(color).add_modifier(Modifier::BOLD);
        let [left, right] = self.eyes();
        [
            Span::styled("{", feathers),
            Span::styled(left, eye),
            Span::styled(",", Style::default().fg(t.status_override)),
            Span::styled(right, eye),
            Span::styled("}", feathers),
        ]
    }
}

/// Draw the owl standing on the bottom edge of `area`, against its right side.
/// `hopping` opens its wings, and lifts it one row if there is one to spare.
pub(super) fn draw_owl(frame: &mut Frame, mood: Mood, color: Color, hopping: bool, area: Rect) {
    if area.width < OWL_WIDTH || area.height < OWL_HEIGHT {
        return;
    }
    let feathers = Style::default().fg(theme().footer_key);
    let owl = vec![
        Line::styled(",___,", feathers),
        Line::from(mood.face(color).to_vec()),
        Line::styled(if hopping { "\\)_(/" } else { "/)_(\\" }, feathers),
    ];
    let lift = u16::from(hopping && area.height > OWL_HEIGHT);
    let perch = Rect::new(
        area.right() - OWL_WIDTH,
        area.bottom() - OWL_HEIGHT - lift,
        OWL_WIDTH,
        OWL_HEIGHT,
    );
    frame.render_widget(Paragraph::new(owl), perch);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Evaluation};
    use ratatui::{Terminal, backend::TestBackend};

    fn course(grades: &[Option<f64>]) -> Course {
        let mut course = Course::new("C".to_string(), 55.0);
        let mut category = Category::new("Exams".to_string(), 100.0);
        for grade in grades {
            let mut evaluation = Evaluation::new("E".to_string());
            evaluation.grade = *grade;
            category.evaluations.push(evaluation);
        }
        course.categories.push(category);
        course
    }

    fn rows(course: &Course, hopping: bool, width: u16, height: u16) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mood = Mood::of(course, &course.path_to_pass());
        terminal
            .draw(|frame| draw_owl(frame, mood, Color::Reset, hopping, frame.area()))
            .unwrap();
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    #[test]
    fn the_face_follows_the_course() {
        for (grades, face) in [
            (vec![None, None], "{-,-}"),
            (vec![Some(100.0), Some(80.0), None], "{^,^}"),
            (vec![Some(60.0), None], "{o,o}"),
            (vec![Some(40.0), None], "{O,o}"),
            (vec![Some(20.0), None], "{O,O}"),
            (vec![Some(5.0), None], "{x,x}"),
        ] {
            assert_eq!(rows(&course(&grades), false, 5, 4)[2], face, "{grades:?}");
        }
    }

    #[test]
    fn it_stands_at_the_bottom_right_and_hops_one_row() {
        let course = course(&[Some(90.0)]);
        let standing = rows(&course, false, 8, 4);
        assert_eq!(standing, ["        ", "   ,___,", "   {^,^}", "   /)_(\\"]);
        let hopping = rows(&course, true, 8, 4);
        assert_eq!(hopping, ["   ,___,", "   {^,^}", "   \\)_(/", "        "]);

        // Without a row to spare it flaps in place.
        let flapping = rows(&course, true, 5, 3);
        assert_eq!(flapping, [",___,", "{^,^}", "\\)_(/"]);
    }

    #[test]
    fn it_stays_away_without_room() {
        let course = course(&[Some(90.0)]);
        for (width, height) in [(4, 4), (8, 2), (1, 1)] {
            let drawn = rows(&course, false, width, height).concat();
            assert!(drawn.trim().is_empty());
        }
    }
}
