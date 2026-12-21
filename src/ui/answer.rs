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

//! The answer to "what do I need?", in words. Every screen that says it says
//! it from here.

use super::theme::theme;
use crate::i18n::Messages;
use crate::model::{Course, Effort, Need, PathToPass, Pending, Plan};
use ratatui::style::Color;

/// The headline, split around its number so the number can be drawn big.
pub(super) struct Answer {
    pub number: Option<f64>,
    before: String,
    after: String,
}

impl Answer {
    pub(super) fn new(course: &Course, path: &PathToPass, m: &Messages) -> Self {
        let text = |before: &str| Self {
            number: None,
            before: before.to_string(),
            after: String::new(),
        };
        match path {
            PathToPass::NoEvaluations => text(m.no_grades_yet),
            PathToPass::Secured if course.next_ungraded().is_some() => text(m.path_secured),
            PathToPass::Secured => text(m.passed),
            PathToPass::Reachable { plan, .. } | PathToPass::GlobalExam { plan } => Self {
                number: Some(plan.hardest()),
                before: m.need.to_string(),
                after: scope(course, plan, m),
            },
            PathToPass::OutOfReach => text(m.cannot_pass),
        }
    }

    /// Everything on one line, number included.
    pub(super) fn sentence(&self) -> String {
        let number = self.number.map(|n| format!("{n:.0}")).unwrap_or_default();
        words([&self.before, &number, &self.after])
    }

    /// The words alone, for when the number is drawn next to them.
    pub(super) fn caption(&self) -> String {
        words([&self.before, "", &self.after])
    }

    /// The number and what it is about, without the verb.
    pub(super) fn short(&self) -> String {
        match self.number {
            Some(number) => format!("{number:.0} {}", self.after),
            None => self.before.clone(),
        }
    }
}

fn words(parts: [&str; 3]) -> String {
    parts
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// Where the hardest grade of `plan` is needed: "in C3", "in Quizzes", or "in
/// each pending one" when everything open needs the same.
fn scope(course: &Course, plan: &Plan, m: &Messages) -> String {
    let hardest = plan.hardest();
    let (here, elsewhere): (Vec<&Need>, Vec<&Need>) = plan
        .needs()
        .iter()
        .partition(|need| need.asked() == hardest);

    if let [only] = here[..] {
        return match only.pending {
            Pending::GlobalExam => m.in_the_global.to_string(),
            Pending::Evaluation(ci, ei) => match course
                .categories
                .get(ci)
                .map(|category| (category, category.evaluations.get(ei)))
            {
                Some((_, Some(evaluation))) => format!("{} {}", m.metric_in, evaluation.name),
                // A category still without evaluations.
                Some((category, None)) => format!("{} {}", m.metric_in, category.name),
                None => m.in_the_undefined.to_string(),
            },
        };
    }
    if elsewhere.is_empty() {
        return if here.iter().any(|need| need.pending == Pending::GlobalExam) {
            m.in_each_open_and_global.to_string()
        } else {
            m.metric_in_each_open.to_string()
        };
    }

    let first = here[0].pending.category();
    let same = here.iter().all(|need| need.pending.category() == first);
    let partly = elsewhere
        .iter()
        .any(|need| need.pending.category() == first);
    match first.and_then(|ci| course.categories.get(ci)) {
        Some(category) if same && !partly => format!("{} {}", m.metric_in, category.name),
        _ => format!("{} {}/{}", m.metric_in, here.len(), plan.needs().len()),
    }
}

/// The highest grade needed on whatever does not need the hardest one, when it
/// needs any.
pub(super) fn needed_on_the_rest(plan: &Plan) -> Option<f64> {
    let hardest = plan.hardest();
    plan.needs()
        .iter()
        .map(Need::asked)
        .filter(|&asked| asked < hardest && asked > 0.0)
        .reduce(f64::max)
}

pub(super) fn path_color(path: &PathToPass) -> Color {
    let t = theme();
    match path {
        PathToPass::NoEvaluations => t.text_muted,
        PathToPass::Secured => t.status_pass,
        PathToPass::Reachable { effort, .. } => match effort {
            Effort::OnTrack => t.status_info,
            Effort::Demanding => t.status_warn,
            Effort::Steep => t.status_override,
        },
        PathToPass::GlobalExam { .. } => t.status_override,
        PathToPass::OutOfReach => t.status_fail,
    }
}
