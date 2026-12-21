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

//! The cursor inside a course: one list where every category is followed by
//! its evaluations.
//!
//! `focus` tells what kind of row the cursor is on, so everything that acts on
//! "the selected category" or "the selected evaluation" keeps working without
//! knowing about rows.

use super::{App, Focus};

/// One row of the course panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetailRow {
    /// A category; one past the last stands for the virtual global exam.
    Category(usize),
    /// An evaluation, as `(category, evaluation)`.
    Evaluation(usize, usize),
}

impl App {
    /// Every row of the selected course, top to bottom.
    pub fn detail_rows(&self) -> Vec<DetailRow> {
        let Some(course) = self.current_course() else {
            return Vec::new();
        };
        let mut rows: Vec<DetailRow> = course
            .categories
            .iter()
            .enumerate()
            .flat_map(|(ci, category)| {
                std::iter::once(DetailRow::Category(ci)).chain(
                    (0..category.evaluations.len()).map(move |ei| DetailRow::Evaluation(ci, ei)),
                )
            })
            .collect();
        if self.shows_virtual_global() {
            rows.push(DetailRow::Category(course.categories.len()));
        }
        rows
    }

    /// The row the cursor is on. `None` while the courses have the focus.
    pub fn detail_cursor(&self) -> Option<DetailRow> {
        match self.focus {
            Focus::Courses => None,
            Focus::Categories => self.selected_category.map(DetailRow::Category),
            Focus::Evaluations => self
                .selected_category
                .zip(self.selected_evaluation)
                .map(|(ci, ei)| DetailRow::Evaluation(ci, ei)),
        }
    }

    fn place_cursor(&mut self, row: DetailRow) {
        match row {
            DetailRow::Category(ci) => {
                self.focus = Focus::Categories;
                self.selected_category = Some(ci);
                self.selected_evaluation = None;
            }
            DetailRow::Evaluation(ci, ei) => {
                self.focus = Focus::Evaluations;
                self.selected_category = Some(ci);
                self.selected_evaluation = Some(ei);
            }
        }
    }

    /// Move the cursor `delta` rows, stopping at both ends.
    pub fn move_in_detail(&mut self, delta: isize) {
        let rows = self.detail_rows();
        let Some(last) = rows.len().checked_sub(1) else {
            return;
        };
        let position = self
            .detail_cursor()
            .and_then(|cursor| rows.iter().position(|row| *row == cursor))
            .map_or(0, |at| at.saturating_add_signed(delta).min(last));
        self.place_cursor(rows[position]);
    }

    /// Move to the next category, or back to the top of this one and then to
    /// the one before.
    pub fn jump_category(&mut self, forward: bool) {
        let rows = self.detail_rows();
        let at = self
            .detail_cursor()
            .and_then(|cursor| rows.iter().position(|row| *row == cursor))
            .unwrap_or(0);
        let is_category = |row: &&DetailRow| matches!(row, DetailRow::Category(_));
        let target = if forward {
            rows.iter().skip(at + 1).find(is_category)
        } else {
            rows.iter().take(at).rev().find(is_category)
        };
        if let Some(row) = target {
            self.place_cursor(*row);
        }
    }

    /// Go into the selected course, straight to the next evaluation without a
    /// grade: it is what one comes to fill in.
    pub fn enter_detail(&mut self) {
        let Some(course) = self.current_course() else {
            return;
        };
        let row = course
            .next_ungraded()
            .map(|(ci, ei)| DetailRow::Evaluation(ci, ei))
            .or_else(|| self.detail_rows().first().copied());
        match row {
            Some(row) => self.place_cursor(row),
            None => self.focus = Focus::Categories,
        }
    }

    pub fn leave_detail(&mut self) {
        self.focus = Focus::Courses;
    }

    pub fn cycle_focus(&mut self) {
        if self.focus == Focus::Courses {
            self.enter_detail();
        } else {
            self.leave_detail();
        }
    }

    /// Put the cursor back on a row that exists after rows came or went.
    pub(super) fn settle_cursor(&mut self) {
        if self.focus == Focus::Courses {
            return;
        }
        let rows = self.detail_rows();
        if self.detail_cursor().is_some_and(|row| rows.contains(&row)) {
            return;
        }
        let category = self
            .selected_category
            .map(DetailRow::Category)
            .filter(|row| rows.contains(row));
        match category.or(rows.last().copied()) {
            Some(row) => self.place_cursor(row),
            None => {
                self.selected_category = None;
                self.selected_evaluation = None;
                self.focus = Focus::Categories;
            }
        }
    }

    /// Move the cursor to the first or last row of the focused panel.
    pub fn goto_first(&mut self) {
        self.goto_end(false);
    }

    pub fn goto_last(&mut self) {
        self.goto_end(true);
    }

    fn goto_end(&mut self, last: bool) {
        if self.focus == Focus::Courses {
            if let Some(end) = self.courses().len().checked_sub(1) {
                self.selected_course = Some(if last { end } else { 0 });
                self.reset_category_selection();
            }
            return;
        }
        let rows = self.detail_rows();
        let row = if last { rows.last() } else { rows.first() };
        if let Some(row) = row {
            self.place_cursor(*row);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Course, Evaluation};

    /// Two categories: one with a graded and an ungraded evaluation, and an
    /// empty one.
    fn app() -> App {
        let mut course = Course::new("C".to_string(), 55.0);
        let mut exams = Category::new("Exams".to_string(), 60.0);
        exams.evaluations = vec![
            Evaluation::with_grade("E1".to_string(), 70.0),
            Evaluation::new("E2".to_string()),
        ];
        course.categories = vec![exams, Category::new("Labs".to_string(), 40.0)];
        let mut app = App {
            selected_course: Some(0),
            selected_category: Some(0),
            ..Default::default()
        };
        app.courses_mut().push(course);
        app
    }

    #[test]
    fn the_cursor_walks_through_every_row_and_stops_at_the_ends() {
        use DetailRow::*;
        let mut app = app();
        assert_eq!(
            app.detail_rows(),
            [Category(0), Evaluation(0, 0), Evaluation(0, 1), Category(1)]
        );
        app.goto_last();
        assert_eq!(app.detail_cursor(), None, "the courses have the focus");

        app.enter_detail();
        assert_eq!(app.detail_cursor(), Some(Evaluation(0, 1)));
        app.move_in_detail(1);
        app.move_in_detail(1);
        assert_eq!(app.detail_cursor(), Some(Category(1)));
        assert_eq!(app.focus, Focus::Categories);
        app.move_in_detail(-10);
        assert_eq!(app.detail_cursor(), Some(Category(0)));
    }

    #[test]
    fn jumping_goes_from_category_to_category() {
        use DetailRow::*;
        let mut app = app();
        app.enter_detail();
        app.jump_category(false);
        assert_eq!(app.detail_cursor(), Some(Category(0)));
        app.jump_category(true);
        assert_eq!(app.detail_cursor(), Some(Category(1)));
        app.jump_category(true);
        assert_eq!(app.detail_cursor(), Some(Category(1)));
    }

    #[test]
    fn the_cursor_settles_when_its_row_is_gone() {
        use DetailRow::*;
        let mut app = app();
        app.enter_detail();
        app.courses_mut()[0].categories[0].evaluations.clear();
        app.settle_cursor();
        assert_eq!(app.detail_cursor(), Some(Category(0)));

        app.courses_mut()[0].categories.clear();
        app.settle_cursor();
        assert_eq!(app.detail_cursor(), None);
        assert_eq!(app.focus, Focus::Categories);
    }
}
