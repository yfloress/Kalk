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

//! Semesters group courses in time, and carry the aggregate metrics computed
//! over them. Past semesters are kept rather than deleted, which is what makes
//! a cumulative average possible.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Course, CourseOutcome, PathToPass};

/// A group of courses taken in the same period.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Semester {
    pub id: Uuid,
    pub name: String,
    /// Display order, lowest first. Separate from the name so renaming never
    /// reshuffles the list.
    pub order: u32,
    pub courses: Vec<Course>,
}

impl Semester {
    pub fn new(name: String, order: u32) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            order,
            courses: Vec::new(),
        }
    }

    /// Total declared credits, `None` when no course declares any.
    pub fn total_credits(&self) -> Option<u32> {
        let sum: u32 = self.courses.iter().filter_map(|c| c.credits).sum();
        if self.courses.iter().any(|c| c.credits.is_some()) {
            Some(sum)
        } else {
            None
        }
    }

    /// Compute the aggregate metrics shown on the dashboard.
    pub fn metrics(&self) -> SemesterMetrics {
        let mut counts = PathCounts::default();
        let mut credits_at_risk: u32 = 0;
        for course in &self.courses {
            match course.path_to_pass() {
                PathToPass::NoEvaluations => {}
                PathToPass::Secured => counts.secured += 1,
                PathToPass::Reachable { .. } | PathToPass::GlobalExam { .. } => {
                    counts.in_play += 1;
                }
                PathToPass::OutOfReach => counts.lost += 1,
            }
            if matches!(
                course.outcome(),
                CourseOutcome::Failing | CourseOutcome::PendingGlobal
            ) {
                credits_at_risk += course.credits.unwrap_or(0);
            }
        }

        // Courses that carry a grade are the basis for averages.
        let with = |value: fn(&Course) -> Option<f64>| -> Vec<(&Course, f64)> {
            self.courses
                .iter()
                .filter_map(|c| value(c).map(|v| (c, v)))
                .collect()
        };
        let graded = with(Course::final_grade);
        // A partial set of credits would silently distort the average, so
        // weight only when every graded course declares them.
        let weighted = !graded.is_empty() && graded.iter().all(|(c, _)| c.credits.is_some());

        let categories = || self.courses.iter().flat_map(|c| &c.categories);
        let total_credits = self.total_credits();
        SemesterMetrics {
            average: mean(&graded, weighted),
            best_case: mean(&with(Course::best_case_grade), weighted),
            weighted,
            counts,
            graded_evaluations: categories().map(|c| c.graded_count()).sum(),
            total_evaluations: categories().map(|c| c.evaluations.len()).sum(),
            total_credits,
            credits_at_risk: total_credits.map(|_| credits_at_risk),
        }
    }

    /// Indices of the courses, the hardest to pass first and the ones with
    /// nothing at stake last.
    ///
    /// Not the lowest grade first: early on a low grade may only mean that
    /// little has been graded. It only breaks ties.
    pub fn by_urgency(&self) -> Vec<usize> {
        let mut order: Vec<(usize, f64, f64)> = self
            .courses
            .iter()
            .enumerate()
            .map(|(i, course)| {
                (
                    i,
                    course.urgency().unwrap_or(-1.0),
                    course.final_grade().unwrap_or(f64::MAX),
                )
            })
            .collect();
        order.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.2.total_cmp(&b.2)));
        order.into_iter().map(|(i, ..)| i).collect()
    }
}

/// How many courses are in each situation. Those without evaluations are in
/// none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PathCounts {
    pub secured: usize,
    pub in_play: usize,
    pub lost: usize,
}

/// Aggregate view of one semester, for the dashboard.
#[derive(Debug, Clone)]
pub struct SemesterMetrics {
    /// Average across courses that have a grade. This is the floor: ungraded
    /// evaluations count as zero.
    pub average: Option<f64>,
    /// The same average if every remaining evaluation were aced — the ceiling.
    pub best_case: Option<f64>,
    /// True when `average` is credit-weighted rather than a plain mean.
    pub weighted: bool,
    pub counts: PathCounts,
    /// Evaluations already graded, across every course.
    pub graded_evaluations: usize,
    pub total_evaluations: usize,
    pub total_credits: Option<u32>,
    /// Credits tied up in courses that are failing or pending a global.
    pub credits_at_risk: Option<u32>,
}

/// Cumulative average across semesters, weighted the same way one semester is.
pub fn cumulative_average(semesters: &[Semester]) -> Option<f64> {
    let graded: Vec<(&Course, f64)> = semesters
        .iter()
        .flat_map(|s| &s.courses)
        .filter_map(|c| c.final_grade().map(|g| (c, g)))
        .collect();

    if graded.is_empty() {
        return None;
    }

    let weighted = graded.iter().all(|(c, _)| c.credits.is_some());
    mean(&graded, weighted)
}

/// Mean of `(course, value)` pairs, weighted by credits when asked for.
/// Falls back to an unweighted mean if the credits add up to nothing.
fn mean(values: &[(&Course, f64)], weighted: bool) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    if weighted {
        let total: u32 = values.iter().map(|(c, _)| c.credits.unwrap_or(0)).sum();
        if total > 0 {
            let sum: f64 = values
                .iter()
                .map(|(c, v)| v * f64::from(c.credits.unwrap_or(0)))
                .sum();
            return Some(sum / f64::from(total));
        }
    }

    let sum: f64 = values.iter().map(|(_, v)| v).sum();
    Some(sum / values.len() as f64)
}
