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

//! Data models for the application.
//!
//! Grade calculation follows a hierarchical structure:
//! Course -> Categories -> Evaluations
//!
//! Each Category has a weight (percentage of final grade) and optional rules
//! (minimum average, drop lowest, averaging method, etc.).
//! Evaluations within a Category are averaged according to the category's rules.
//! Ungraded evaluations are treated as 0 in all calculations,
//! reflecting the real current standing of the student.
//!
//! Grade scale: 0-100, with 55 as passing grade by default.

mod attendance;
mod category;
mod global;
mod outlook;
mod plan;
mod semester;

#[cfg(test)]
mod plan_tests;
#[cfg(test)]
mod tests;

pub use attendance::{Attendance, AttendanceAction};
pub use category::{AveragingMethod, Category, CategoryRules, MinimumNotMetAction};
pub use outlook::{Effort, PathToPass};
pub use plan::{Need, Pending, Plan};
pub use semester::{Semester, SemesterMetrics, cumulative_average};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Default passing grade (0-100 scale)
pub const DEFAULT_PASSING_GRADE: f64 = 55.0;

/// Minimum valid grade
pub const MIN_GRADE: f64 = 0.0;

/// Maximum valid grade
pub const MAX_GRADE: f64 = 100.0;

/// Passing grades below this are taken as a sign that the user is working on
/// another scale — 4 on the Chilean 1-7, 5 on a 0-10 — rather than a course
/// that genuinely passes at 7 out of 100.
///
/// Kalk only implements 0-100.  Left unguarded,
/// another scale is accepted silently and then judged with 0-100 rounding,
/// which reports a Chilean 3.5 as a pass.  Rejecting is the honest answer
/// until scales are a real feature.
pub const IMPLAUSIBLE_PASSING_GRADE: f64 = 20.0;

/// Whether a passing grade looks like it belongs to a scale Kalk cannot judge.
/// Zero is allowed: it means "no minimum", not "another scale".
pub fn is_unsupported_scale(passing_grade: f64) -> bool {
    passing_grade > MIN_GRADE && passing_grade < IMPLAUSIBLE_PASSING_GRADE
}

// =============================================================================
// Evaluation
// =============================================================================

/// Represents a single evaluation within a category.
/// Evaluations are averaged equally within their category unless
/// the category has `weighted_evaluations` enabled, in which case
/// each evaluation carries its own weight (must sum to 100%).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evaluation {
    pub id: Uuid,
    pub name: String,
    /// Grade obtained (None if not yet graded). Scale: 0-100
    pub grade: Option<f64>,
    /// Individual weight within the category (0-100%).
    /// Only used when `CategoryRules::weighted_evaluations` is true.
    /// `None` means equal weight (default behavior).
    #[serde(default)]
    pub weight: Option<f64>,
}

impl Evaluation {
    pub fn new(name: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            grade: None,
            weight: None,
        }
    }

    #[cfg(test)]
    pub fn with_grade(name: String, grade: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            grade: Some(grade.clamp(MIN_GRADE, MAX_GRADE)),
            weight: None,
        }
    }

    #[cfg(test)]
    pub fn with_weight(name: String, grade: f64, weight: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            grade: Some(grade.clamp(MIN_GRADE, MAX_GRADE)),
            weight: Some(weight.clamp(0.0, MAX_GRADE)),
        }
    }
}

// =============================================================================
// Weight Validation
// =============================================================================

/// Validation status for course weights.
#[derive(Debug, Clone, PartialEq)]
pub enum WeightValidation {
    /// Weights sum to 100%
    Valid,
    /// Weights sum to less than 100%
    Under(f64),
    /// Weights sum to more than 100%
    Over(f64),
    /// No categories defined
    Empty,
}

// =============================================================================
// Global Exam
// =============================================================================

/// How the global exam affects the final grade.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub enum GlobalExamPolicy {
    /// No global exam available for this course.
    #[default]
    None,

    /// `nota_final = nota_semestral * semester_weight + nota_global * global_weight`
    ///
    /// `semester_weight + global_weight` should equal 1.0 (validated at input).
    Weighted {
        semester_weight: f64,
        global_weight: f64,
    },

    /// The global exam grade replaces the worst evaluation in the target
    /// category, then the entire course grade is recalculated from scratch.
    ReplacesWorstGrade,
}

/// Eligibility requirements to take the global exam.
///
/// Every field defaults to `None` (no restriction — anyone can take it).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalEligibility {
    /// Minimum semester grade required to be eligible. `None` = no minimum.
    #[serde(default)]
    pub min_grade: Option<f64>,
    /// Only eligible while this category averages *below* the threshold.
    /// Recovery exams are often reserved for the students who did badly.
    #[serde(default)]
    pub only_if_category_below: Option<CategoryThreshold>,
}

/// A category referenced by position, with a grade threshold.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryThreshold {
    pub category_idx: usize,
    pub average: f64,
}

/// Ceilings a taken global exam places on the final grade.
///
/// Models recovery exams that let you pass but never score well: sitting one
/// and passing might cap the course at 55, failing it at 54.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct GlobalOutcome {
    #[serde(default)]
    pub cap_if_passed: Option<f64>,
    #[serde(default)]
    pub cap_if_failed: Option<f64>,
}

// =============================================================================
// Course Grade Result
// =============================================================================

/// The result of computing a course's final grade, accounting for category rules.
#[derive(Debug, Clone)]
pub struct CourseGradeResult {
    /// The computed final grade (semester grade, before global)
    pub grade: f64,
    /// Whether the grade was overridden by a failed minimum requirement
    pub overridden_by: Option<String>,
    /// Whether the student needs a global exam
    pub needs_global: bool,
    /// Categories that failed their minimum average requirement
    pub failed_minimums: Vec<FailedMinimum>,
    /// Categories with individual evaluations below the per-eval minimum
    pub eval_violations: Vec<EvalViolation>,
    /// Grade after applying the global exam. `None` when no global was taken
    /// or the course has no global policy configured.
    pub grade_after_global: Option<f64>,
}

/// Where a course stands overall.  Computed by [`Course::outcome`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourseOutcome {
    NoData,
    Passing,
    Failing,
    /// Hinges on a global exam not taken yet and still winnable.
    PendingGlobal,
}

/// A category that failed its minimum average requirement.
#[derive(Debug, Clone)]
pub struct FailedMinimum {
    pub category_idx: usize,
    pub category_name: String,
    pub average: f64,
    pub required: f64,
    pub action: MinimumNotMetAction,
    /// True when this entry was created from a per-evaluation minimum
    /// violation rather than a category-level minimum average failure.
    pub from_per_eval: bool,
    /// True while the grades still to come could meet the minimum. It keeps
    /// the course from passing, but its consequence waits: telling a student
    /// they have a 0 when half the quizzes are ahead would be false.
    pub still_open: bool,
}

/// A category with individual evaluation violations.
#[derive(Debug, Clone)]
pub struct EvalViolation {
    pub category_idx: usize,
    pub failing_indices: Vec<usize>,
    pub required: f64,
}

// =============================================================================
// Course
// =============================================================================

/// Represents a course with its evaluation categories.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Course {
    pub id: Uuid,
    pub name: String,
    /// Minimum grade required to pass (default: 55.0)
    pub passing_grade: f64,
    pub categories: Vec<Category>,

    /// Credits (SCT, ECTS, ...). `None` falls back to unweighted averages.
    #[serde(default)]
    pub credits: Option<u32>,

    /// Global exam policy for this course.
    #[serde(default)]
    pub global_policy: GlobalExamPolicy,
    /// Eligibility requirements to take the global exam.
    #[serde(default)]
    pub global_eligibility: GlobalEligibility,
    /// Ceilings the global exam imposes on the final grade once taken.
    #[serde(default)]
    pub global_outcome: GlobalOutcome,
    /// Attendance requirement, if the course has one.
    #[serde(default)]
    pub attendance: Attendance,
    /// Grade obtained in the global exam. `None` = hasn't taken it yet.
    #[serde(default)]
    pub global_exam_grade: Option<f64>,
    /// For `ReplacesWorstGrade`: which category the global targets.
    /// `None` = auto-detect from the category that triggered `RequiresGlobal`.
    #[serde(default)]
    pub global_target_category: Option<usize>,
}

impl Course {
    pub fn new(name: String, passing_grade: f64) -> Self {
        Self {
            id: Uuid::new_v4(),
            name,
            passing_grade: passing_grade.clamp(MIN_GRADE, MAX_GRADE),
            categories: Vec::new(),
            credits: None,
            global_policy: GlobalExamPolicy::None,
            global_eligibility: GlobalEligibility::default(),
            global_outcome: GlobalOutcome::default(),
            attendance: Attendance::default(),
            global_exam_grade: None,
            global_target_category: None,
        }
    }

    pub fn from_template(name: String, passing_grade: f64, template: &CourseTemplate) -> Self {
        let categories = template
            .categories
            .iter()
            .map(|ct| {
                let evaluations = (1..=ct.default_evaluation_count)
                    .map(|i| Evaluation::new(format!("{} {}", ct.name, i)))
                    .collect();
                let mut cat = Category::with_evaluations(ct.name.clone(), ct.weight, evaluations);
                cat.rules = ct.rules.clone();
                cat
            })
            .collect();

        Self {
            id: Uuid::new_v4(),
            name,
            passing_grade: passing_grade.clamp(MIN_GRADE, MAX_GRADE),
            categories,
            credits: None,
            global_policy: template.global_policy.clone(),
            global_eligibility: template.global_eligibility.clone(),
            global_outcome: GlobalOutcome::default(),
            attendance: Attendance::default(),
            global_exam_grade: None,
            global_target_category: None,
        }
    }

    // =========================================================================
    // Grade Calculation
    // =========================================================================

    /// Compute the full grade result with all rule checks.
    pub fn compute_grade(&self) -> CourseGradeResult {
        let mut result = self.compute_grade_uncapped();
        self.apply_ceilings(&mut result);
        result
    }

    /// Lower the grade to whatever ceilings apply: attendance shortfalls,
    /// `CapFinalGrade` rules, and the caps a taken global exam imposes.
    ///
    /// Kept apart from the weighting logic so the ceilings apply to every path
    /// through it, including the early returns for `FailCourse` and
    /// `FinalEqualsAverage`.
    fn apply_ceilings(&self, result: &mut CourseGradeResult) {
        // Attendance is a gate no grade can open.
        if self.attendance.fails_course() {
            result.grade = MIN_GRADE;
            result.grade_after_global = result.grade_after_global.map(|_| MIN_GRADE);
            result.needs_global = false;
            return;
        }

        let mut ceiling: Option<f64> = None;
        for failure in &result.failed_minimums {
            if failure.action == MinimumNotMetAction::CapFinalGrade
                && !failure.still_open
                && let Some(cap) = self
                    .categories
                    .get(failure.category_idx)
                    .and_then(|c| c.rules.cap_final_grade)
            {
                ceiling = Some(ceiling.map_or(cap, |current: f64| current.min(cap)));
            }
        }

        // Replacing a grade already recalculated the rules, ceilings included.
        let from_rules = ceiling;
        let mut after_global =
            ceiling.filter(|_| self.global_policy != GlobalExamPolicy::ReplacesWorstGrade);
        // The global's own ceiling depends on whether it was passed.
        if let Some(after) = result.grade_after_global {
            let from_exam = if self.is_passing_grade(after) {
                self.global_outcome.cap_if_passed
            } else {
                self.global_outcome.cap_if_failed
            };
            if let Some(cap) = from_exam {
                after_global = Some(after_global.map_or(cap, |current: f64| current.min(cap)));
            }
        }

        if let Some(cap) = from_rules {
            result.grade = result.grade.min(cap);
        }
        if let Some(cap) = after_global {
            result.grade_after_global = result.grade_after_global.map(|g| g.min(cap));
        }
    }

    fn compute_grade_uncapped(&self) -> CourseGradeResult {
        let mut failed_minimums = Vec::new();
        let mut eval_violations = Vec::new();
        let mut needs_global = false;

        // No evaluations at all → nothing to check, grade is 0 with no flags.
        let has_evals = self.has_evaluations();

        // Check all category rules (only when there are evaluations)
        for (idx, cat) in self.categories.iter().enumerate() {
            if !has_evals {
                break;
            }
            // Check minimum average requirement
            if let Some(min_avg) = cat.rules.minimum_average
                && let Some(avg) = cat.average_grade()
                && avg < min_avg
            {
                failed_minimums.push(FailedMinimum {
                    category_idx: idx,
                    category_name: cat.name.clone(),
                    average: avg,
                    required: min_avg,
                    action: cat.rules.on_minimum_not_met,
                    from_per_eval: false,
                    still_open: cat.could_average(min_avg),
                });
            }

            // Check per-evaluation minimum (independent action)
            if let Some(failing) = cat.evals_below_minimum()
                && !failing.is_empty()
            {
                eval_violations.push(EvalViolation {
                    category_idx: idx,
                    failing_indices: failing.clone(),
                    required: cat.rules.minimum_per_evaluation.unwrap_or(0.0),
                });

                let avg = cat.average_grade().unwrap_or(0.0);
                failed_minimums.push(FailedMinimum {
                    category_idx: idx,
                    category_name: cat.name.clone(),
                    average: avg,
                    required: cat.rules.minimum_per_evaluation.unwrap_or(0.0),
                    action: cat.rules.on_min_per_eval_not_met,
                    from_per_eval: true,
                    still_open: false,
                });
            }

            // Check "at least one eval >= X" requirement (independent action)
            if let Some(false) = cat.any_eval_meets_minimum() {
                let avg = cat.average_grade().unwrap_or(0.0);
                failed_minimums.push(FailedMinimum {
                    category_idx: idx,
                    category_name: cat.name.clone(),
                    average: avg,
                    required: cat.rules.minimum_one_eval.unwrap_or(0.0),
                    action: cat.rules.on_min_one_eval_not_met,
                    from_per_eval: false,
                    still_open: cat.graded_count() < cat.evaluations.len(),
                });
            }
        }

        // Calculate the normal weighted grade
        let normal_grade: f64 = self
            .categories
            .iter()
            .filter_map(|c| c.weighted_contribution())
            .sum();

        // Apply minimum-not-met consequences
        // FailCourse takes highest priority — grade is 0, course is auto-failed
        let fail_course_failures: Vec<&FailedMinimum> = failed_minimums
            .iter()
            .filter(|f| f.action == MinimumNotMetAction::FailCourse && !f.still_open)
            .collect();

        if let Some(worst) = fail_course_failures.iter().min_by(|a, b| {
            a.average
                .partial_cmp(&b.average)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            return CourseGradeResult {
                grade: 0.0,
                overridden_by: Some(worst.category_name.clone()),
                needs_global: false,
                failed_minimums,
                eval_violations,
                grade_after_global: None,
            };
        }

        // If any category with FinalEqualsAverage fails, use the worst one
        let final_equals_avg_failures: Vec<&FailedMinimum> = failed_minimums
            .iter()
            .filter(|f| f.action == MinimumNotMetAction::FinalEqualsAverage && !f.still_open)
            .collect();

        if let Some(worst) = final_equals_avg_failures.iter().min_by(|a, b| {
            a.average
                .partial_cmp(&b.average)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            return CourseGradeResult {
                grade: worst.average.min(self.highest_failing_grade()),
                overridden_by: Some(worst.category_name.clone()),
                needs_global: false,
                failed_minimums,
                eval_violations,
                grade_after_global: None,
            };
        }

        // Check for RequiresGlobal
        let requires_global_failures: Vec<&FailedMinimum> = failed_minimums
            .iter()
            .filter(|f| {
                f.action == MinimumNotMetAction::RequiresGlobal
                    // Without a global exam it is a consequence like the rest.
                    && !(f.still_open && self.global_policy == GlobalExamPolicy::None)
            })
            .collect();

        if !requires_global_failures.is_empty() {
            if self.global_policy == GlobalExamPolicy::None {
                // No global exam configured — treat RequiresGlobal as
                // FinalEqualsAverage so the course shows as FAILED with
                // the worst failing category's average as its grade.
                if let Some(worst) = requires_global_failures.iter().min_by(|a, b| {
                    a.average
                        .partial_cmp(&b.average)
                        .unwrap_or(std::cmp::Ordering::Equal)
                }) {
                    return CourseGradeResult {
                        grade: worst.average.min(self.highest_failing_grade()),
                        overridden_by: Some(worst.category_name.clone()),
                        needs_global: false,
                        failed_minimums,
                        eval_violations,
                        grade_after_global: None,
                    };
                }
            } else {
                needs_global = true;
            }
        }

        // If the semester grade is below passing and a global policy is
        // configured, the student needs the global exam even when no
        // individual category triggered RequiresGlobal.  This covers the
        // common rule "NP < passing_grade => must take global".
        if !needs_global
            && self.global_policy != GlobalExamPolicy::None
            && has_evals
            && !self.is_passing_grade(normal_grade)
        {
            needs_global = true;
        }

        // A ceiling below passing fails the course whatever the average. An exam
        // that replaces a grade can lift it, so it is there for that too.
        if !needs_global
            && self.global_policy == GlobalExamPolicy::ReplacesWorstGrade
            && failed_minimums.iter().any(|f| self.caps_below_passing(f))
        {
            needs_global = true;
        }

        // Compute post-global grade if a global exam grade has been entered
        let grade_after_global = self.compute_grade_after_global(normal_grade);

        CourseGradeResult {
            grade: normal_grade,
            overridden_by: None,
            needs_global,
            failed_minimums,
            eval_violations,
            grade_after_global,
        }
    }

    // =========================================================================
    // Weight Helpers
    // =========================================================================

    /// Get total weight of all categories.
    pub fn total_weight(&self) -> f64 {
        self.categories.iter().map(|c| c.weight).sum()
    }

    /// Get the remaining weight to reach 100%.
    /// Returns 0.0 if already at or above 100%.
    pub fn remaining_weight(&self) -> f64 {
        (100.0 - self.total_weight()).max(0.0)
    }

    /// Validate that category weights sum to 100%.
    pub fn validate_weights(&self) -> WeightValidation {
        if self.categories.is_empty() {
            return WeightValidation::Empty;
        }

        let total = self.total_weight();
        let tolerance = 0.01;

        if (total - 100.0).abs() < tolerance {
            WeightValidation::Valid
        } else if total < 100.0 {
            WeightValidation::Under(total)
        } else {
            WeightValidation::Over(total)
        }
    }

    /// Auto-balance weights: distribute equally among all categories.
    pub fn auto_balance_weights(&mut self) {
        if self.categories.is_empty() {
            return;
        }

        let count = self.categories.len() as f64;
        let equal_weight = 100.0 / count;

        for cat in &mut self.categories {
            cat.weight = (equal_weight * 10.0).round() / 10.0;
        }

        // Adjust last category to ensure exact 100%
        let total: f64 = self.categories.iter().map(|c| c.weight).sum();
        if let Some(last) = self.categories.last_mut() {
            last.weight += 100.0 - total;
        }
    }

    // =========================================================================
    // Query Helpers
    // =========================================================================

    /// Round grade according to university rules (0.5+ rounds up to nearest integer).
    pub fn round_grade(grade: f64) -> f64 {
        grade.round()
    }

    /// Check if a grade is passing (considering rounding: 54.5+ = 55 = pass).
    pub fn is_passing_grade(&self, grade: f64) -> bool {
        Self::round_grade(grade) >= self.passing_grade
    }

    /// Check if the course has any evaluations at all.
    pub fn has_evaluations(&self) -> bool {
        self.categories.iter().any(|c| !c.evaluations.is_empty())
    }

    /// After-global grade once the global is taken, semester grade otherwise.
    pub fn final_grade(&self) -> Option<f64> {
        if !self.has_evaluations() {
            return None;
        }
        let result = self.compute_grade();
        Some(result.grade_after_global.unwrap_or(result.grade))
    }

    fn caps_below_passing(&self, failure: &FailedMinimum) -> bool {
        failure.action == MinimumNotMetAction::CapFinalGrade
            && self.categories[failure.category_idx]
                .rules
                .cap_final_grade
                .is_some_and(|cap| !self.is_passing_grade(cap))
    }

    /// Best grade of a failed course: a rule broken with a passing average
    /// still fails, by a point.
    fn highest_failing_grade(&self) -> f64 {
        (self.passing_grade.ceil() - 1.0).max(MIN_GRADE)
    }

    /// Whether the course passes with its grades as they are, counting the
    /// global exam only if it was needed and taken.
    pub(super) fn passes(&self) -> bool {
        let result = self.compute_grade();
        if result.needs_global
            && let Some(replaced) = self.with_worst_replaced()
        {
            let grade = result.grade_after_global;
            return replaced.passes() && grade.is_some_and(|grade| self.is_passing_grade(grade));
        }
        let blocked = result.failed_minimums.iter().any(|f| match f.action {
            MinimumNotMetAction::FailCourse | MinimumNotMetAction::FinalEqualsAverage => true,
            // Otherwise what counts is how the exam goes.
            MinimumNotMetAction::RequiresGlobal => self.global_policy == GlobalExamPolicy::None,
            MinimumNotMetAction::CapFinalGrade => self.caps_below_passing(f),
        });
        let grade = if result.needs_global {
            result.grade_after_global
        } else {
            Some(result.grade)
        };
        self.has_evaluations()
            && !blocked
            && grade.is_some_and(|grade| self.is_passing_grade(grade))
    }

    /// The only place that decides whether a course passes. The UI renders
    /// this verdict, it must not re-derive it.
    pub fn outcome(&self) -> CourseOutcome {
        if !self.has_evaluations() {
            CourseOutcome::NoData
        } else if self.passes() {
            CourseOutcome::Passing
        } else if self.compute_grade().needs_global && self.needed_in_global().is_some() {
            CourseOutcome::PendingGlobal
        } else {
            CourseOutcome::Failing
        }
    }

    // =========================================================================
    // Templates
    // =========================================================================

    /// Convert this course's structure to a reusable template.
    /// Preserves category structure (name, weight, evaluation count, rules)
    /// and global exam configuration, not the actual grades.
    pub fn to_template(&self, template_name: String, description: String) -> CourseTemplate {
        let categories = self
            .categories
            .iter()
            .map(|cat| {
                CategoryTemplate::with_rules(
                    &cat.name,
                    cat.weight,
                    cat.evaluations.len(),
                    cat.rules.clone(),
                )
            })
            .collect();

        CourseTemplate {
            name: template_name,
            description,
            categories,
            global_policy: self.global_policy.clone(),
            global_eligibility: self.global_eligibility.clone(),
        }
    }

    /// Generate a description string based on course structure.
    /// Format: "3x Certamen (80%) + 3x Control (20%)"
    /// Returns an empty string if there are no categories (caller handles i18n).
    pub fn generate_template_description(&self) -> String {
        if self.categories.is_empty() {
            return String::new();
        }

        self.categories
            .iter()
            .map(|c| format!("{}x {} ({:.0}%)", c.evaluations.len(), c.name, c.weight))
            .collect::<Vec<_>>()
            .join(" + ")
    }
}

// =============================================================================
// Templates
// =============================================================================

/// Template for a category when creating a course from template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryTemplate {
    pub name: String,
    pub weight: f64,
    pub default_evaluation_count: usize,
    /// Rules to apply to this category (uses default if not specified).
    #[serde(default)]
    pub rules: CategoryRules,
}

impl CategoryTemplate {
    pub fn new(name: &str, weight: f64, count: usize) -> Self {
        Self {
            name: name.to_string(),
            weight,
            default_evaluation_count: count,
            rules: CategoryRules::default(),
        }
    }

    pub fn with_rules(name: &str, weight: f64, count: usize, rules: CategoryRules) -> Self {
        Self {
            name: name.to_string(),
            weight,
            default_evaluation_count: count,
            rules,
        }
    }
}

/// Pre-defined course structure template.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseTemplate {
    pub name: String,
    pub description: String,
    pub categories: Vec<CategoryTemplate>,
    /// Global exam policy saved with the template.
    #[serde(default)]
    pub global_policy: GlobalExamPolicy,
    /// Global eligibility requirements saved with the template.
    #[serde(default)]
    pub global_eligibility: GlobalEligibility,
}

impl CourseTemplate {
    pub fn new(name: &str, description: &str, categories: Vec<CategoryTemplate>) -> Self {
        Self {
            name: name.to_string(),
            description: description.to_string(),
            categories,
            global_policy: GlobalExamPolicy::None,
            global_eligibility: GlobalEligibility::default(),
        }
    }
}
