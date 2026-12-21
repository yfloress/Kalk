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
//! Where a course is headed: the ceiling it can still reach, how much room is
//! left, and how far it sits from passing.
//!
//! The grade Kalk shows is already the floor — ungraded evaluations count as
//! zero — so these answer the other half: the best case, and what is still in
//! play to get there.

use super::{Course, CourseOutcome, MAX_GRADE, MIN_GRADE, Plan};

/// How much the grade still needed asks for, next to what passing takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effort {
    /// Keeping up passing grades is enough.
    OnTrack,
    /// Above the passing grade, in the lower half of what is left above it.
    Demanding,
    /// Closer to full marks than to a bare pass.
    Steep,
}

/// What stands between a course and passing it. [`Course::outcome`] judges
/// the grade as it is today; this says what it takes from here on.
#[derive(Debug, Clone, PartialEq)]
pub enum PathToPass {
    /// Nothing to judge yet.
    NoEvaluations,
    /// Passes even if everything still open scores zero.
    Secured,
    /// Passes by following `plan`, without a global exam.
    Reachable { plan: Plan, effort: Effort },
    /// Passes only by sitting the global exam, which `plan` includes.
    GlobalExam { plan: Plan },
    /// Not even full marks on everything left would do.
    OutOfReach,
}

impl Course {
    /// The highest final grade still reachable: full marks on everything
    /// ungraded, including the global exam when one is configured.
    ///
    /// `None` when the course has no evaluations to judge.
    pub fn best_case_grade(&self) -> Option<f64> {
        if !self.has_evaluations() {
            return None;
        }

        // Recomputed on a filled-in copy so every category rule (drop lowest,
        // minimums, global policy) applies to the best case exactly as it
        // does to the current standing.
        let mut ideal = self.with_everything_open();
        for category in &mut ideal.categories {
            for evaluation in &mut category.evaluations {
                if evaluation.grade.is_none() {
                    evaluation.grade = Some(MAX_GRADE);
                }
            }
        }
        // The global exam only counts for whoever still needs it by then, and
        // is allowed to sit it.
        if ideal.global_exam_grade.is_none()
            && ideal.compute_grade().needs_global
            && ideal.is_eligible_for_global()
        {
            ideal.global_exam_grade = Some(MAX_GRADE);
        }

        ideal.final_grade()
    }

    /// Whether any evaluation in the course carries a grade yet.
    pub fn has_any_grade(&self) -> bool {
        self.categories
            .iter()
            .any(|c| c.evaluations.iter().any(|e| e.grade.is_some()))
    }

    /// Share of the final grade (0-100) that no evaluation has settled yet.
    ///
    /// A category with no evaluations counts as entirely pending: nothing in
    /// it has been decided. Categories that drop their lowest grades make this
    /// an upper bound rather than an exact figure.
    pub fn pending_weight(&self) -> f64 {
        self.categories
            .iter()
            .map(|category| {
                if category.evaluations.is_empty() {
                    return category.weight;
                }

                let pending_share = if category.rules.weighted_evaluations {
                    let total = category.total_eval_weight();
                    if total <= 0.0 {
                        1.0
                    } else {
                        let pending: f64 = category
                            .evaluations
                            .iter()
                            .filter(|e| e.grade.is_none())
                            .map(|e| e.weight.unwrap_or(0.0))
                            .sum();
                        pending / total
                    }
                } else {
                    let pending = category.evaluations.len() - category.graded_count();
                    pending as f64 / category.evaluations.len() as f64
                };

                category.weight * pending_share
            })
            .sum()
    }

    /// What it takes to pass from where the course stands.
    pub fn path_to_pass(&self) -> PathToPass {
        let outcome = self.outcome();
        if outcome == CourseOutcome::NoData {
            return PathToPass::NoEvaluations;
        }
        // Asked even of a course that passes today: a grade still to come may
        // have a minimum of its own, which only counts once it is graded.
        if let Some(plan) = self.plan() {
            if plan.hardest() <= MIN_GRADE {
                return PathToPass::Secured;
            }
            let effort = self.effort_for(plan.hardest());
            return PathToPass::Reachable { plan, effort };
        }
        if outcome == CourseOutcome::Passing {
            return PathToPass::Secured;
        }
        match self.plan_with_global() {
            Some(plan) => PathToPass::GlobalExam { plan },
            None => PathToPass::OutOfReach,
        }
    }

    fn effort_for(&self, grade: f64) -> Effort {
        if grade <= self.passing_grade {
            Effort::OnTrack
        } else if grade <= (self.passing_grade + MAX_GRADE) / 2.0 {
            Effort::Demanding
        } else {
            Effort::Steep
        }
    }

    /// How urgently a course needs attention, higher first; `None` when
    /// nothing is at stake. One that depends on its global outranks any that
    /// can still pass without it, and a lost one comes last: attention no
    /// longer changes its result.
    pub(super) fn urgency(&self) -> Option<f64> {
        match self.path_to_pass() {
            PathToPass::NoEvaluations | PathToPass::Secured => None,
            PathToPass::Reachable { plan, .. } => Some(plan.hardest()),
            PathToPass::GlobalExam { plan } => Some(MAX_GRADE + plan.hardest()),
            PathToPass::OutOfReach => Some(MIN_GRADE),
        }
    }

    /// First evaluation still without a grade, as `(category, evaluation)`.
    /// This is the one a "what do I need" hint should talk about.
    pub fn next_ungraded(&self) -> Option<(usize, usize)> {
        self.categories
            .iter()
            .enumerate()
            .find_map(|(ci, category)| {
                category
                    .evaluations
                    .iter()
                    .position(|e| e.grade.is_none())
                    .map(|ei| (ci, ei))
            })
    }
}
