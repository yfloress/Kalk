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

//! What a course still asks for: the one solver behind every "you need X".
//!
//! It never does algebra on the rules. It asks [`Course::passes`], the same
//! verdict shown on screen, about courses with the open grades filled in, so a
//! recommendation cannot disagree with what happens once it is followed.

use super::{Category, CategoryRules, Course, Evaluation, GlobalExamPolicy, MAX_GRADE, MIN_GRADE};

/// Points an evaluation must be able to give up on its own before it is asked
/// for less than the rest. Below this, one shared number is easier to follow.
const WORTH_SPLITTING: f64 = 5.0;

/// Something without a grade yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pending {
    /// As `(category, evaluation)`. Past the end of the real course for the
    /// parts of it that are not set up yet.
    Evaluation(usize, usize),
    GlobalExam,
}

impl Pending {
    pub fn category(self) -> Option<usize> {
        match self {
            Self::Evaluation(category, _) => Some(category),
            Self::GlobalExam => None,
        }
    }
}

/// The lowest grade that `pending` may get, if the others get theirs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Need {
    pub pending: Pending,
    pub grade: f64,
}

impl Need {
    /// The grade as it is asked for: whole, and never short of what it takes.
    pub fn asked(&self) -> f64 {
        self.grade.ceil()
    }
}

/// Everything still open, each with the grade it needs. Never empty.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    needs: Vec<Need>,
}

impl Plan {
    pub fn needs(&self) -> &[Need] {
        &self.needs
    }

    /// The highest grade asked for.
    pub fn hardest(&self) -> f64 {
        self.needs.iter().map(Need::asked).fold(MIN_GRADE, f64::max)
    }

    pub fn grade_for(&self, pending: Pending) -> Option<f64> {
        self.needs
            .iter()
            .find(|need| need.pending == pending)
            .map(Need::asked)
    }
}

impl Course {
    /// The least it takes to pass without a global exam that has not been
    /// taken. `None` when full marks would not do, or nothing is open.
    pub(super) fn plan(&self) -> Option<Plan> {
        self.solve(false)
    }

    /// The same, sitting the global exam too.
    pub(super) fn plan_with_global(&self) -> Option<Plan> {
        if self.global_policy == GlobalExamPolicy::None || self.global_exam_grade.is_some() {
            return None;
        }
        self.solve(true)
    }

    /// The lowest global exam grade that passes with every other grade as it
    /// stands. `None` when none does.
    pub fn needed_in_global(&self) -> Option<f64> {
        if self.global_policy == GlobalExamPolicy::None || self.global_exam_grade.is_some() {
            return None;
        }
        let mut trial = Trial::new(self.clone(), vec![Pending::GlobalExam]);
        trial.lowest_shared(&[0])
    }

    fn solve(&self, with_global: bool) -> Option<Plan> {
        let course = self.with_everything_open();
        let mut open: Vec<Pending> = course
            .categories
            .iter()
            .enumerate()
            .flat_map(|(ci, category)| {
                category
                    .evaluations
                    .iter()
                    .enumerate()
                    .filter(|(_, evaluation)| evaluation.grade.is_none())
                    .map(move |(ei, _)| Pending::Evaluation(ci, ei))
            })
            .collect();
        if with_global {
            open.push(Pending::GlobalExam);
        }
        if open.is_empty() {
            return None;
        }
        Trial::new(course, open).solve()
    }

    /// The course with one ungraded evaluation standing in for each part not
    /// set up yet: categories without evaluations, and weight no category has
    /// claimed. Left out they would count as lost, and a course still being
    /// typed in would be declared failed.
    ///
    /// Stand-ins only fill empty categories or come last, so indices into the
    /// real course stay valid.
    pub(super) fn with_everything_open(&self) -> Course {
        let stand_in = || Evaluation::new(String::new());
        let mut course = self.clone();
        for category in &mut course.categories {
            if category.evaluations.is_empty() && category.weight > 0.0 {
                let mut evaluation = stand_in();
                evaluation.weight = category.rules.weighted_evaluations.then_some(100.0);
                category.evaluations.push(evaluation);
            }
        }
        let unclaimed = self.remaining_weight();
        if unclaimed > 0.01 {
            course.categories.push(Category::with_rules(
                String::new(),
                unclaimed,
                vec![stand_in()],
                CategoryRules::default(),
            ));
        }
        course
    }
}

/// A copy of the course to try grades on.
struct Trial {
    course: Course,
    open: Vec<Pending>,
    grades: Vec<f64>,
    /// More is not always better with a global exam in play: some are only
    /// open to whoever did badly enough.
    with_global: bool,
}

impl Trial {
    fn new(course: Course, open: Vec<Pending>) -> Self {
        Self {
            with_global: open.contains(&Pending::GlobalExam),
            grades: vec![MAX_GRADE; open.len()],
            course,
            open,
        }
    }

    fn passes(&mut self) -> bool {
        for (pending, grade) in self.open.iter().zip(&self.grades) {
            match *pending {
                Pending::Evaluation(ci, ei) => {
                    self.course.categories[ci].evaluations[ei].grade = Some(*grade);
                }
                Pending::GlobalExam => self.course.global_exam_grade = Some(*grade),
            }
        }
        self.course.passes() && (!self.with_global || self.course.is_eligible_for_global())
    }

    fn passes_with(&mut self, who: &[usize], grade: f64) -> bool {
        let before = self.grades.clone();
        for &i in who {
            self.grades[i] = grade;
        }
        let passes = self.passes();
        self.grades = before;
        passes
    }

    /// The lowest grade that passes when everyone in `who` gets it and the
    /// rest keep theirs.
    fn lowest_shared(&mut self, who: &[usize]) -> Option<f64> {
        if self.passes_with(who, MIN_GRADE) {
            return Some(MIN_GRADE);
        }
        let (mut fails, mut works) = if self.with_global {
            let first = (1..=MAX_GRADE as u32)
                .map(f64::from)
                .find(|&grade| self.passes_with(who, grade))?;
            (first - 1.0, first)
        } else if self.passes_with(who, MAX_GRADE) {
            (MIN_GRADE, MAX_GRADE)
        } else {
            return None;
        };
        while works - fails > 1e-6 {
            let middle = (fails + works) / 2.0;
            if self.passes_with(who, middle) {
                works = middle;
            } else {
                fails = middle;
            }
        }
        // The search stops a hair above the boundary; left there, a needed 69
        // would be asked for as 70.
        let whole = works.round();
        let exact = (works - whole).abs() < 1e-5 && self.passes_with(who, whole);
        Some(if exact { whole } else { works })
    }

    /// Start from one grade shared by all, then let go of it whoever can score
    /// clearly less without it mattering.
    fn solve(mut self) -> Option<Plan> {
        let mut free: Vec<usize> = (0..self.open.len()).collect();
        match self.lowest_shared(&free) {
            Some(shared) => self.grades.fill(shared),
            // An exam reserved for low averages can need far more than the
            // grades that leave it open.
            None if self.with_global => return self.solve_apart(),
            None => return None,
        }

        loop {
            let level = self.grades[free[0]];
            let less = (level - WORTH_SPLITTING).max(MIN_GRADE);
            let (mut loose, held): (Vec<usize>, Vec<usize>) =
                free.iter().partition(|&&i| self.passes_with(&[i], less));
            if level <= MIN_GRADE || loose.is_empty() {
                break;
            }
            // Each could give in, but not all at once: a rule needs some of
            // them, whichever they are.
            if held.is_empty() {
                let settled = self.settle(&loose, less);
                loose.retain(|&i| i != settled);
                if loose.is_empty() {
                    break;
                }
            }
            let lower = self.lowest_shared(&loose).unwrap_or(level).min(level);
            for &i in &loose {
                self.grades[i] = lower;
            }
            free = loose;
        }

        Some(self.into_plan())
    }

    /// Pick, among those that could each drop to `less` but not together, the
    /// one that has to stay: from a category that cannot do without all of its
    /// own, and there the one that frees the others the most.
    fn settle(&mut self, loose: &[usize], less: f64) -> usize {
        let bound: Vec<usize> = loose
            .iter()
            .copied()
            .filter(|&i| {
                let together: Vec<usize> = loose
                    .iter()
                    .copied()
                    .filter(|&j| self.open[i].category() == self.open[j].category())
                    .collect();
                !self.passes_with(&together, less)
            })
            .collect();
        let candidates = if bound.is_empty() { loose } else { &bound };
        candidates
            .iter()
            .map(|&settled| {
                let others: Vec<usize> = loose.iter().copied().filter(|&i| i != settled).collect();
                (settled, self.lowest_shared(&others).unwrap_or(MAX_GRADE))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(loose[0], |(settled, _)| settled)
    }

    /// One grade for each side of the bargain: the category whose average must
    /// stay low, the other evaluations, and the global exam.
    fn solve_apart(mut self) -> Option<Plan> {
        let reserved = self
            .course
            .global_eligibility
            .only_if_category_below
            .as_ref()
            .map(|threshold| threshold.category_idx);
        let (exam, evaluations): (Vec<usize>, Vec<usize>) =
            (0..self.open.len()).partition(|&i| self.open[i] == Pending::GlobalExam);
        let (low, others): (Vec<usize>, Vec<usize>) = evaluations
            .into_iter()
            .partition(|&i| reserved.is_some() && self.open[i].category() == reserved);
        for who in [low, others, exam] {
            let lowest = self.lowest_shared(&who)?;
            for i in who {
                self.grades[i] = lowest;
            }
        }
        Some(self.into_plan())
    }

    fn into_plan(self) -> Plan {
        let needs = self.open.into_iter().zip(self.grades);
        Plan {
            needs: needs
                .map(|(pending, grade)| Need { pending, grade })
                .collect(),
        }
    }
}
