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

//! Checks every recommendation against the verdict it leads to, on thousands
//! of made-up courses with every rule Kalk knows.

use super::*;

/// A small fixed-seed generator, so a failure is the same on every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % sides
    }

    fn one_in(&mut self, sides: u64) -> bool {
        self.roll(sides) == 0
    }

    fn action(&mut self) -> MinimumNotMetAction {
        MinimumNotMetAction::ALL[self.roll(4) as usize]
    }

    fn course(&mut self) -> Course {
        let mut course = Course::new("C".to_string(), 55.0);
        let weights: &[f64] =
            [&[100.0][..], &[60.0, 40.0], &[50.0, 30.0, 20.0]][self.roll(3) as usize];
        for weight in weights {
            course.categories.push(self.category(*weight));
        }
        if self.one_in(2) {
            course.global_policy = if self.one_in(3) {
                course.global_target_category = self.one_in(2).then_some(weights.len() - 1);
                GlobalExamPolicy::ReplacesWorstGrade
            } else {
                GlobalExamPolicy::Weighted {
                    semester_weight: 0.7,
                    global_weight: 0.3,
                }
            };
            course.global_eligibility.min_grade = self.one_in(3).then_some(35.0);
            course.global_outcome.cap_if_passed = self.one_in(5).then_some(55.0);
            if self.one_in(6) {
                course.global_eligibility.only_if_category_below = Some(CategoryThreshold {
                    category_idx: 0,
                    average: 60.0,
                });
            }
        }
        course
    }

    fn category(&mut self, weight: f64) -> Category {
        let mut rules = CategoryRules {
            cap_final_grade: Some(54.0),
            round_before_weighting: self.one_in(6),
            ..Default::default()
        };
        if self.one_in(4) {
            rules.drop_lowest = 1;
        }
        if self.one_in(8) {
            rules.averaging_method = AveragingMethod::Geometric;
        }
        if self.one_in(4) {
            rules.minimum_average = Some(40.0 + 5.0 * self.roll(6) as f64);
            rules.on_minimum_not_met = self.action();
        }
        if self.one_in(8) {
            rules.minimum_per_evaluation = Some(30.0);
            rules.on_min_per_eval_not_met = self.action();
        }
        if self.one_in(8) {
            rules.minimum_one_eval = Some(60.0);
            rules.on_min_one_eval_not_met = self.action();
        }
        let evaluations = (0..1 + self.roll(4))
            .map(|i| {
                let mut evaluation = Evaluation::new(format!("E{i}"));
                evaluation.grade = (self.roll(5) < 3).then(|| self.roll(101) as f64);
                evaluation
            })
            .collect();
        Category::with_rules("K".to_string(), weight, evaluations, rules)
    }
}

/// `course` once each pending item gets what `grade` says for its need.
fn followed(course: &Course, plan: &Plan, grade: impl Fn(&Need) -> f64) -> Course {
    let mut course = course.clone();
    for need in plan.needs() {
        let grade = Some(grade(need).max(0.0));
        match need.pending {
            Pending::Evaluation(ci, ei) => course.categories[ci].evaluations[ei].grade = grade,
            Pending::GlobalExam => course.global_exam_grade = grade,
        }
    }
    course
}

/// The course in one line per category, for failure messages.
fn brief(course: &Course) -> String {
    let categories: Vec<String> = course
        .categories
        .iter()
        .map(|category| {
            let grades: Vec<_> = category.evaluations.iter().map(|e| e.grade).collect();
            format!("{}% {grades:?} {:?}", category.weight, category.rules)
        })
        .collect();
    format!(
        "{:?} {:?} {:?}\n{}",
        course.global_policy,
        course.global_eligibility,
        course.global_outcome,
        categories.join("\n")
    )
}

fn passes(course: &Course) -> bool {
    course.outcome() == CourseOutcome::Passing
}

fn for_each_course(mut check: impl FnMut(&Course, PathToPass)) {
    let mut dice = Dice(7);
    for _ in 0..3_000 {
        let course = dice.course();
        let path = course.path_to_pass();
        check(&course, path);
    }
}

#[test]
fn following_a_recommendation_always_passes() {
    for_each_course(|course, path| {
        let (PathToPass::Reachable { plan, .. } | PathToPass::GlobalExam { plan }) = path else {
            return;
        };
        let done = followed(course, &plan, Need::asked);
        assert!(passes(&done), "{plan:?}\n{}", brief(course));
        // And whoever sat the global exam was allowed to.
        let sat = plan.grade_for(Pending::GlobalExam).is_some();
        assert!(!sat || done.is_eligible_for_global(), "{}", brief(course));
    });
}

#[test]
fn no_recommendation_asks_for_more_than_it_takes() {
    for_each_course(|course, path| {
        let PathToPass::Reachable { plan, .. } = path else {
            return;
        };
        let hardest = plan.hardest();
        let short = followed(course, &plan, |_| hardest - 1.0);
        assert!(!passes(&short), "{hardest} for all\n{}", brief(course));

        // Nobody could score clearly less with the others doing exactly their
        // part. Rounding every need up would hide it under the slack.
        for lucky in plan.needs().iter().filter(|need| need.asked() > 0.0) {
            let done = followed(course, &plan, |need| {
                let slack = if need == lucky { 7.0 } else { 0.0 };
                need.grade - slack
            });
            assert!(!passes(&done), "{lucky:?} of {plan:?}\n{}", brief(course));
        }
    });
}

#[test]
fn a_lost_course_is_lost_and_a_secured_one_secured() {
    let mut dice = Dice(11);
    for_each_course(|course, path| {
        let open = |grade: &mut dyn FnMut() -> f64, global: Option<f64>| {
            let mut course = course.clone();
            for category in &mut course.categories {
                for evaluation in &mut category.evaluations {
                    if evaluation.grade.is_none() {
                        evaluation.grade = Some(grade());
                    }
                }
            }
            if course.compute_grade().needs_global && course.is_eligible_for_global() {
                course.global_exam_grade = global;
            }
            course
        };
        match path {
            PathToPass::OutOfReach => {
                assert!(
                    !passes(&open(&mut || 100.0, Some(100.0))),
                    "{}",
                    brief(course)
                );
                for _ in 0..20 {
                    let lucky = open(&mut || dice.roll(101) as f64, Some(100.0));
                    assert!(!passes(&lucky), "{}", brief(&lucky));
                }
            }
            PathToPass::Secured => {
                assert!(passes(&open(&mut || 0.0, None)), "{}", brief(course));
            }
            _ => {}
        }
    });
}

#[test]
fn meeting_one_need_never_makes_the_others_harder() {
    for_each_course(|course, path| {
        let PathToPass::Reachable { plan, .. } = path else {
            return;
        };
        let Pending::Evaluation(ci, ei) = plan.needs()[0].pending else {
            return;
        };
        let mut next = course.clone();
        next.categories[ci].evaluations[ei].grade = Some(plan.needs()[0].asked());
        match next.path_to_pass() {
            PathToPass::Secured => {}
            PathToPass::Reachable { plan: left, .. } => {
                assert!(left.hardest() <= plan.hardest(), "{plan:?} {left:?}");
            }
            other => panic!("{other:?} after {plan:?}\n{}", brief(course)),
        }
    });
}

/// Exams at 60% and quizzes at 40%, one of each still open.
fn two_categories() -> Course {
    let mut course = Course::new("C".to_string(), 55.0);
    for (name, weight, grade) in [("Exams", 60.0, 60.0), ("Quizzes", 40.0, 40.0)] {
        let evaluations = vec![
            Evaluation::with_grade("First".to_string(), grade),
            Evaluation::new("Second".to_string()),
        ];
        course.categories.push(Category::with_evaluations(
            name.to_string(),
            weight,
            evaluations,
        ));
    }
    course
}

fn plan_of(course: &Course) -> Plan {
    match course.path_to_pass() {
        PathToPass::Reachable { plan, .. } => plan,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_minimum_in_one_category_does_not_raise_the_rest() {
    let mut course = two_categories();
    let exam = Pending::Evaluation(0, 1);
    let quiz = Pending::Evaluation(1, 1);
    // (18 + 8) + x * 0.5 = 54.5
    let even = plan_of(&course);
    assert_eq!(even.grade_for(exam), Some(57.0));
    assert_eq!(even.grade_for(quiz), Some(57.0));

    // The quizzes must average 60, so the second one needs 80. With that the
    // exam is left with (54.5 - 18 - 24) / 0.3.
    course.categories[1].rules.minimum_average = Some(60.0);
    course.categories[1].rules.on_minimum_not_met = MinimumNotMetAction::FailCourse;
    let split = plan_of(&course);
    assert_eq!(split.grade_for(quiz), Some(80.0));
    assert_eq!(split.grade_for(exam), Some(42.0));
}

#[test]
fn an_evaluation_that_will_be_dropped_is_not_asked_for() {
    let mut course = Course::new("C".to_string(), 55.0);
    let mut category = Category::new("Quizzes".to_string(), 100.0);
    category.rules.drop_lowest = 1;
    category.evaluations = vec![
        Evaluation::with_grade("Q1".to_string(), 40.0),
        Evaluation::new("Q2".to_string()),
        Evaluation::new("Q3".to_string()),
    ];
    course.categories.push(category);
    // Two of the three count: 40 and a 69, or a pair that makes up for it.
    let plan = plan_of(&course);
    let mut asked: Vec<f64> = plan.needs().iter().map(Need::asked).collect();
    asked.sort_by(f64::total_cmp);
    assert_eq!(asked.len(), 2);
    assert!(passes(&followed(&course, &plan, Need::asked)));
}

#[test]
fn a_passing_course_is_not_secured_while_a_low_grade_could_still_fail_it() {
    let mut course = two_categories();
    for category in &mut course.categories {
        category.evaluations[0].grade = Some(100.0);
    }
    course.categories[0].evaluations[1].grade = Some(80.0);
    assert_eq!(course.path_to_pass(), PathToPass::Secured);

    // The last quiz may not go under 30.
    course.categories[1].rules.minimum_per_evaluation = Some(30.0);
    course.categories[1].rules.on_min_per_eval_not_met = MinimumNotMetAction::FailCourse;
    assert_eq!(course.outcome(), CourseOutcome::Passing);
    assert_eq!(
        plan_of(&course).grade_for(Pending::Evaluation(1, 1)),
        Some(30.0)
    );
}

#[test]
fn a_minimum_waits_for_the_grades_that_could_meet_it() {
    // 60% exams: 60 and one open; 40% quizzes: 40 and one open, must average 60.
    for action in [
        MinimumNotMetAction::FailCourse,
        MinimumNotMetAction::FinalEqualsAverage,
        MinimumNotMetAction::CapFinalGrade,
    ] {
        let mut course = two_categories();
        course.categories[1].rules.minimum_average = Some(60.0);
        course.categories[1].rules.on_minimum_not_met = action;
        course.categories[1].rules.cap_final_grade = Some(54.0);
        assert_eq!(course.final_grade(), Some(26.0), "{action:?}");
        assert_eq!(course.outcome(), CourseOutcome::Failing);

        // Exams alone would pass, but not with the quizzes still short.
        course.categories[0].evaluations[1].grade = Some(100.0);
        course.categories[0].evaluations[0].grade = Some(100.0);
        assert_eq!(course.final_grade(), Some(68.0), "{action:?}");
        assert_eq!(course.outcome(), CourseOutcome::Failing, "{action:?}");
        assert!(matches!(
            course.path_to_pass(),
            PathToPass::Reachable { .. }
        ));

        // Once nothing can meet it any more, the consequence is real.
        course.categories[1].evaluations[1].grade = Some(70.0);
        assert!(course.final_grade().unwrap() <= 54.0, "{action:?}");
        assert_eq!(course.path_to_pass(), PathToPass::OutOfReach);
    }
}

#[test]
fn breaking_a_rule_with_a_passing_average_fails_with_the_grade_just_below() {
    let mut course = Course::new("C".to_string(), 55.0);
    let mut category = Category::new("Quizzes".to_string(), 100.0);
    category
        .evaluations
        .push(Evaluation::with_grade("Q1".to_string(), 57.0));
    category.rules.minimum_average = Some(60.0);
    course.categories.push(category);
    assert_eq!(course.final_grade(), Some(54.0));
    assert_eq!(course.outcome(), CourseOutcome::Failing);

    course.categories[0].evaluations[0].grade = Some(40.0);
    assert_eq!(course.final_grade(), Some(40.0));
}

#[test]
fn an_exam_that_replaces_the_worst_grade_can_meet_the_minimum_it_broke() {
    // Tests average 40 of a minimum of 50; the rest is excellent.
    let mut course = two_categories();
    course.categories[0].evaluations = vec![
        Evaluation::with_grade("T1".to_string(), 20.0),
        Evaluation::with_grade("T2".to_string(), 60.0),
    ];
    course.categories[1].evaluations = vec![Evaluation::with_grade("W".to_string(), 100.0)];
    course.categories[0].rules.minimum_average = Some(50.0);
    course.categories[0].rules.on_minimum_not_met = MinimumNotMetAction::CapFinalGrade;
    course.categories[0].rules.cap_final_grade = Some(54.0);
    course.global_policy = GlobalExamPolicy::ReplacesWorstGrade;
    course.global_target_category = Some(0);

    assert_eq!(course.final_grade(), Some(54.0));
    let PathToPass::GlobalExam { plan } = course.path_to_pass() else {
        panic!("{:?}", course.path_to_pass());
    };
    assert_eq!(plan.grade_for(Pending::GlobalExam), Some(40.0));

    course.global_exam_grade = Some(40.0);
    assert_eq!(course.outcome(), CourseOutcome::Passing);
    assert_eq!(course.final_grade(), Some(70.0));
}
