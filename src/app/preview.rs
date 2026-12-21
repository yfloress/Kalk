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

//! What the grade being typed would do, before it is saved.

use super::numbers::parse_percent;
use super::{App, Screen};
use crate::model::{Course, Evaluation};

/// The selected course as it would be with the form confirmed.
pub struct Preview {
    pub course: Course,
    /// The grade typed, if any.
    pub grade: Option<f64>,
}

impl App {
    /// `None` when no grade is being entered, or it cannot be read yet.
    pub fn preview_grade(&self) -> Option<Preview> {
        let mut course = self.current_course()?.clone();
        let grade = match self.screen {
            Screen::EnteringGlobalGrade => {
                let grade = parse_percent(&self.edit_global_grade).ok()?;
                course.global_exam_grade = grade;
                grade
            }
            Screen::EditingEvaluation { is_new } => {
                let grade = parse_percent(&self.edit_grade).ok()?;
                let weight = parse_percent(&self.edit_eval_weight).ok()?;
                let category = course.categories.get_mut(self.selected_category?)?;
                if is_new {
                    category
                        .evaluations
                        .push(Evaluation::new(self.edit_name.trim().to_string()));
                }
                let index = if is_new {
                    category.evaluations.len() - 1
                } else {
                    self.selected_evaluation?
                };
                let weighted = category.rules.weighted_evaluations;
                let evaluation = category.evaluations.get_mut(index)?;
                evaluation.grade = grade;
                evaluation.weight = weight.filter(|_| weighted);
                grade
            }
            _ => return None,
        };
        Some(Preview { course, grade })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, PathToPass};

    #[test]
    fn it_answers_for_the_grade_being_typed_and_changes_nothing() {
        let mut course = Course::new("C".to_string(), 55.0);
        let mut category = Category::new("Exams".to_string(), 100.0);
        category.evaluations = vec![
            Evaluation::new("E1".to_string()),
            Evaluation::new("E2".to_string()),
        ];
        course.categories.push(category);
        let mut app = App {
            selected_course: Some(0),
            selected_category: Some(0),
            selected_evaluation: Some(0),
            ..Default::default()
        };
        app.courses_mut().push(course);
        assert!(app.preview_grade().is_none(), "no form is open");

        let hardest = |app: &App| match app.preview_grade().unwrap().course.path_to_pass() {
            PathToPass::Reachable { plan, .. } => plan.hardest(),
            other => panic!("{other:?}"),
        };
        app.start_edit_evaluation();
        assert_eq!(hardest(&app), 55.0);
        app.edit_grade = "70".into();
        assert_eq!(hardest(&app), 39.0);
        app.edit_grade = "7.0.".into();
        assert!(app.preview_grade().is_none());
        assert_eq!(app.current_evaluation().unwrap().grade, None);
    }
}
