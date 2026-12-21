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

//! Global exam logic for courses.
//!
//! This module contains all methods on `Course` related to the global exam:
//! computing the post-global grade, checking eligibility, calculating the
//! needed global grade, resolving the target category, and simulating grade
//! replacement. Extracted from `model/mod.rs` to keep file sizes manageable.

use super::{Course, GlobalExamPolicy, MAX_GRADE, MIN_GRADE, MinimumNotMetAction};

impl Course {
    // =========================================================================
    // Global Exam — Post-Global Grade
    // =========================================================================

    /// Compute the final grade after applying the global exam.
    ///
    /// Returns `None` if no global exam has been taken or the course has no
    /// global policy. Returns `Some(grade)` with the recalculated grade.
    pub(crate) fn compute_grade_after_global(&self, semester_grade: f64) -> Option<f64> {
        let global_grade = self.global_exam_grade?;

        match &self.global_policy {
            GlobalExamPolicy::None => None,
            GlobalExamPolicy::Weighted {
                semester_weight,
                global_weight,
            } => {
                let final_grade = semester_grade * semester_weight + global_grade * global_weight;
                Some(final_grade)
            }
            GlobalExamPolicy::ReplacesWorstGrade => {
                let replaced = self.with_worst_replaced()?;
                Some(replaced.compute_grade().grade)
            }
        }
    }

    // =========================================================================
    // Global Exam — Target Category Resolution
    // =========================================================================

    /// Resolve which category the global exam targets.
    ///
    /// If `global_target_category` is set explicitly, use it. Otherwise,
    /// auto-detect by finding the first category whose `RequiresGlobal` rule
    /// was triggered (failed its minimum).
    pub(crate) fn resolve_global_target_category(&self) -> Option<usize> {
        if let Some(idx) = self.global_target_category
            && idx < self.categories.len()
        {
            return Some(idx);
        }

        // Auto-detect: find the first category with any RequiresGlobal action
        // that actually fails its corresponding rule.
        for (idx, cat) in self.categories.iter().enumerate() {
            // Check minimum_average + on_minimum_not_met
            if cat.rules.on_minimum_not_met == MinimumNotMetAction::RequiresGlobal
                && let Some(min_avg) = cat.rules.minimum_average
                && let Some(avg) = cat.average_grade()
                && avg < min_avg
            {
                return Some(idx);
            }

            // Check minimum_per_evaluation + on_min_per_eval_not_met
            if cat.rules.on_min_per_eval_not_met == MinimumNotMetAction::RequiresGlobal
                && let Some(failing) = cat.evals_below_minimum()
                && !failing.is_empty()
            {
                return Some(idx);
            }

            // Check minimum_one_eval + on_min_one_eval_not_met
            if cat.rules.on_min_one_eval_not_met == MinimumNotMetAction::RequiresGlobal
                && let Some(false) = cat.any_eval_meets_minimum()
            {
                return Some(idx);
            }
        }

        // If no category explicitly triggers RequiresGlobal but there IS a
        // global policy, default to the first category (common for
        // ReplacesWorstGrade where the user can take the global voluntarily).
        if !self.categories.is_empty() {
            Some(0)
        } else {
            None
        }
    }

    // =========================================================================
    // Global Exam — Grade Replacement
    // =========================================================================

    /// The course once the global exam has taken the place of the worst grade
    /// in its target category. Every rule applies to it again, so a minimum
    /// that grade was breaking can be met. `None` unless the policy replaces
    /// and the exam was taken.
    pub(super) fn with_worst_replaced(&self) -> Option<Course> {
        if self.global_policy != GlobalExamPolicy::ReplacesWorstGrade {
            return None;
        }
        let exam = self.global_exam_grade?;
        let target = self.resolve_global_target_category()?;
        let mut course = self.clone();
        course.global_policy = GlobalExamPolicy::None;
        course.global_exam_grade = None;
        // The exam has been sat: what it was required for is settled.
        for category in &mut course.categories {
            category.rules.waive_required_global();
        }
        let worst = course
            .categories
            .get_mut(target)?
            .evaluations
            .iter_mut()
            .filter(|evaluation| evaluation.grade.is_some())
            .min_by(|a, b| {
                a.grade
                    .partial_cmp(&b.grade)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })?;
        worst.grade = Some(exam.clamp(MIN_GRADE, MAX_GRADE));
        Some(course)
    }

    // =========================================================================
    // Global Exam — Eligibility
    // =========================================================================

    /// Check if the student is eligible to take the global exam.
    ///
    /// Returns `false` when the course has no global policy. When eligibility
    /// restrictions are configured, the semester grade must fall within the
    /// allowed range.
    pub fn is_eligible_for_global(&self) -> bool {
        if self.global_policy == GlobalExamPolicy::None {
            return false;
        }

        let semester_grade = self.compute_grade().grade;
        let elig = &self.global_eligibility;

        if let Some(min) = elig.min_grade
            && semester_grade < min
        {
            return false;
        }

        // Some are reserved for whoever did badly in a category.
        if let Some(threshold) = &elig.only_if_category_below
            && let Some(average) = self
                .categories
                .get(threshold.category_idx)
                .and_then(|category| category.average_grade())
            && average >= threshold.average
        {
            return false;
        }

        true
    }
}
