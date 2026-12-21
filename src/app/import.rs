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

//! AI import: schema definition, tolerant JSON parser, and conversion to the
//! internal course model.
//!
//! The user pastes a JSON blob produced by an AI from a syllabus PDF/image.
//! The blob is sanitised (markdown code fences stripped, whitespace trimmed),
//! validated against [`IMPORT_SCHEMA_VERSION`], and converted to a [`Course`]
//! with freshly generated UUIDs.  Name collisions are resolved by appending
//! a localisable "(copia)" / "(copy)" suffix.

use serde::{Deserialize, Serialize};

use crate::i18n::Messages;
use crate::model::{
    Attendance, AttendanceAction, AveragingMethod, Category, CategoryRules, CategoryThreshold,
    Course, DEFAULT_PASSING_GRADE, Evaluation, GlobalEligibility, GlobalExamPolicy, GlobalOutcome,
    MAX_GRADE, MIN_GRADE, MinimumNotMetAction,
};

/// Version of the import schema this build understands.  Bump when making
/// breaking changes to the JSON shape so older blobs are rejected explicitly
/// instead of silently miscompiling into a corrupt course.
pub const IMPORT_SCHEMA_VERSION: u32 = 1;

// =============================================================================
// Schema
// =============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSchema {
    #[serde(default = "default_schema_version")]
    pub schema_version: u32,
    pub name: String,
    #[serde(default = "default_passing_grade")]
    pub passing_grade: f64,
    #[serde(default)]
    pub credits: Option<u32>,
    #[serde(default)]
    pub attendance: Option<ImportAttendance>,
    #[serde(default)]
    pub global_exam: Option<ImportGlobal>,
    #[serde(default)]
    pub categories: Vec<ImportCategory>,
    /// What the AI assumed or could not express, for the student to check.
    /// Shown in the preview and not kept.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

fn default_schema_version() -> u32 {
    IMPORT_SCHEMA_VERSION
}
fn default_passing_grade() -> f64 {
    DEFAULT_PASSING_GRADE
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportGlobal {
    /// One of `"none"`, `"weighted"`, `"replaces_worst"`.
    pub policy: String,
    #[serde(default)]
    pub semester_weight: Option<f64>,
    #[serde(default)]
    pub global_weight: Option<f64>,
    /// Category whose worst grade `replaces_worst` replaces.
    #[serde(default)]
    pub replaces_in_category: Option<String>,
    #[serde(default)]
    pub min_grade: Option<f64>,
    /// Only eligible while this category averages below `below_average`.
    #[serde(default)]
    pub only_if_category_below: Option<ImportCategoryThreshold>,
    #[serde(default)]
    pub cap_if_passed: Option<f64>,
    #[serde(default)]
    pub cap_if_failed: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportAttendance {
    #[serde(default)]
    pub required_percent: Option<f64>,
    /// `"warn_only"` or `"fails_course"`.
    #[serde(default)]
    pub if_not_met: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportCategoryThreshold {
    pub category: String,
    pub below_average: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportCategory {
    pub name: String,
    pub weight: f64,
    #[serde(default)]
    pub drop_lowest: Option<usize>,
    #[serde(default)]
    pub minimum_average: Option<f64>,
    #[serde(default)]
    pub minimum_per_evaluation: Option<f64>,
    #[serde(default)]
    pub minimum_one_eval: Option<f64>,
    /// Each one of `"final_equals_average"`, `"requires_global"`,
    /// `"fail_course"`, `"cap_final_grade"`.
    #[serde(default)]
    pub on_minimum_not_met: Option<String>,
    #[serde(default)]
    pub on_min_per_eval_not_met: Option<String>,
    #[serde(default)]
    pub on_min_one_eval_not_met: Option<String>,
    #[serde(default)]
    pub weighted_evaluations: Option<bool>,
    /// One of `"arithmetic"`, `"geometric"`.
    #[serde(default)]
    pub averaging_method: Option<String>,
    #[serde(default)]
    pub round_before_weighting: Option<bool>,
    /// Ceiling used when an action is `cap_final_grade`.
    #[serde(default)]
    pub cap_final_grade: Option<f64>,
    /// Names of categories that must be completed before this one.
    #[serde(default)]
    pub requires_categories: Vec<String>,
    #[serde(default)]
    pub evaluations: Vec<ImportEvaluation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportEvaluation {
    pub name: String,
    #[serde(default)]
    pub grade: Option<f64>,
    #[serde(default)]
    pub weight: Option<f64>,
}

// =============================================================================
// Errors
// =============================================================================

#[derive(Debug)]
pub enum ImportError {
    InvalidJson(serde_json::Error),
    UnsupportedSchema(u32),
    EmptyName,
    NoCategories,
    /// A passing grade only another scale would use (a 4 out of 7). The
    /// grades would be on that scale too, so there is no safe way to keep it.
    UnsupportedScale(f64),
}

impl ImportError {
    /// Render the error as a human-readable, translatable string.
    pub fn user_message(&self, m: &Messages) -> String {
        match self {
            ImportError::InvalidJson(e) => {
                format!("{}: {}", m.import_err_invalid_json, e)
            }
            ImportError::UnsupportedSchema(v) => {
                format!(
                    "{} {} (expected {})",
                    m.import_err_schema_version, v, IMPORT_SCHEMA_VERSION
                )
            }
            ImportError::EmptyName => m.import_err_empty_name.to_string(),
            ImportError::NoCategories => m.import_err_no_categories.to_string(),
            ImportError::UnsupportedScale(passing) => {
                format!("{} ({})", m.import_err_unsupported_scale, passing)
            }
        }
    }
}

// =============================================================================
// Parsing
// =============================================================================

/// The JSON object inside `raw`, without whatever an AI put around it: code
/// fences, a greeting, a closing remark. All of it comes back when there is no
/// object, for the parser to complain about.
pub fn sanitize_json_input(raw: &str) -> String {
    let object = raw
        .find('{')
        .zip(raw.rfind('}'))
        .filter(|(start, end)| start < end)
        .map(|(start, end)| &raw[start..=end]);
    object.unwrap_or(raw.trim()).to_string()
}

/// Parse raw clipboard text into a validated [`ImportSchema`].
pub fn parse(raw: &str) -> Result<ImportSchema, ImportError> {
    let cleaned = sanitize_json_input(raw);
    let schema: ImportSchema = serde_json::from_str(&cleaned).map_err(ImportError::InvalidJson)?;

    if schema.schema_version != IMPORT_SCHEMA_VERSION {
        return Err(ImportError::UnsupportedSchema(schema.schema_version));
    }
    if schema.name.trim().is_empty() {
        return Err(ImportError::EmptyName);
    }
    if schema.categories.is_empty() {
        return Err(ImportError::NoCategories);
    }
    if crate::model::is_unsupported_scale(schema.passing_grade) {
        return Err(ImportError::UnsupportedScale(schema.passing_grade));
    }

    Ok(schema)
}

// =============================================================================
// Conversion to internal model
// =============================================================================

/// Convert a validated [`ImportSchema`] into a fresh [`Course`].
///
/// `existing_names` is consulted to ensure the new course gets a unique name.
/// `copy_suffix` is the localised word ("copia" / "copy") used when a
/// collision is detected.
pub fn to_course(schema: &ImportSchema, existing_names: &[&str], copy_suffix: &str) -> Course {
    let final_name = unique_name(schema.name.trim(), existing_names, copy_suffix);

    let mut course = Course::new(final_name, schema.passing_grade.clamp(MIN_GRADE, MAX_GRADE));
    course.credits = schema.credits.filter(|c| *c > 0);

    if let Some(a) = &schema.attendance
        && let Some(required) = a.required_percent
    {
        course.attendance = Attendance {
            total_classes: None,
            missed: 0,
            required_percent: Some(required.clamp(0.0, 100.0)),
            action: match a.if_not_met.as_deref() {
                Some("fails_course") => AttendanceAction::FailCourse,
                _ => AttendanceAction::WarnOnly,
            },
        };
    }

    if let Some(g) = &schema.global_exam {
        course.global_policy = match g.policy.as_str() {
            "weighted" => GlobalExamPolicy::Weighted {
                semester_weight: as_fraction(g.semester_weight.unwrap_or(0.7)),
                global_weight: as_fraction(g.global_weight.unwrap_or(0.3)),
            },
            "replaces_worst" | "replaces_worst_grade" => GlobalExamPolicy::ReplacesWorstGrade,
            _ => GlobalExamPolicy::None,
        };
        course.global_eligibility = GlobalEligibility {
            min_grade: g.min_grade,
            only_if_category_below: g.only_if_category_below.as_ref().and_then(|c| {
                category_index(schema, &c.category).map(|idx| CategoryThreshold {
                    category_idx: idx,
                    average: c.below_average,
                })
            }),
        };
        course.global_target_category = g
            .replaces_in_category
            .as_ref()
            .and_then(|name| category_index(schema, name));
        course.global_outcome = GlobalOutcome {
            cap_if_passed: g.cap_if_passed,
            cap_if_failed: g.cap_if_failed,
        };
    }

    course.categories = schema
        .categories
        .iter()
        .map(|ic| {
            let evaluations: Vec<Evaluation> = ic
                .evaluations
                .iter()
                .map(|ie| {
                    let mut e = Evaluation::new(ie.name.clone());
                    e.grade = ie.grade.map(|g| g.clamp(MIN_GRADE, MAX_GRADE));
                    e.weight = ie.weight.map(|w| w.clamp(0.0, 100.0));
                    e
                })
                .collect();

            let averaging_method = match ic.averaging_method.as_deref() {
                Some("geometric") => AveragingMethod::Geometric,
                _ => AveragingMethod::Arithmetic,
            };

            let rules = CategoryRules {
                minimum_average: ic.minimum_average,
                on_minimum_not_met: parse_action(ic.on_minimum_not_met.as_deref()),
                drop_lowest: ic.drop_lowest.unwrap_or(0),
                averaging_method,
                minimum_per_evaluation: ic.minimum_per_evaluation,
                on_min_per_eval_not_met: parse_action(ic.on_min_per_eval_not_met.as_deref()),
                minimum_one_eval: ic.minimum_one_eval,
                on_min_one_eval_not_met: parse_action(ic.on_min_one_eval_not_met.as_deref()),
                round_before_weighting: ic.round_before_weighting.unwrap_or(false),
                weighted_evaluations: ic.weighted_evaluations.unwrap_or(false),
                cap_final_grade: ic.cap_final_grade,
                requires_categories: ic
                    .requires_categories
                    .iter()
                    .filter_map(|name| category_index(schema, name))
                    .collect(),
            };

            Category::with_rules(ic.name.clone(), ic.weight.max(0.0), evaluations, rules)
        })
        .collect();

    course
}

/// Position of the category called `name`. An AI may change its case or leave
/// a space behind when it writes the name a second time.
fn category_index(schema: &ImportSchema, name: &str) -> Option<usize> {
    let plain = |name: &str| name.trim().to_lowercase();
    schema
        .categories
        .iter()
        .position(|category| plain(&category.name) == plain(name))
}

/// The global weights are fractions, but the course form shows them as
/// percentages and an AI may copy "70" straight from a syllabus. Anything
/// above 1 can only be a percentage.
fn as_fraction(weight: f64) -> f64 {
    let fraction = if weight > 1.0 { weight / 100.0 } else { weight };
    fraction.clamp(0.0, 1.0)
}

/// Map a minimum-not-met action name onto the enum. Anything unrecognised
/// falls back to the default rather than failing the whole import.
fn parse_action(raw: Option<&str>) -> MinimumNotMetAction {
    match raw {
        Some("requires_global") => MinimumNotMetAction::RequiresGlobal,
        Some("fail_course") => MinimumNotMetAction::FailCourse,
        Some("cap_final_grade") => MinimumNotMetAction::CapFinalGrade,
        _ => MinimumNotMetAction::FinalEqualsAverage,
    }
}

/// Compute the sum of category weights, used by the preview to warn the user
/// when the import does not add up to 100%.
pub fn total_weight(schema: &ImportSchema) -> f64 {
    schema.categories.iter().map(|c| c.weight).sum()
}

/// Total number of evaluations across all categories.
pub fn total_evaluations(schema: &ImportSchema) -> usize {
    schema.categories.iter().map(|c| c.evaluations.len()).sum()
}

fn unique_name(name: &str, existing: &[&str], copy_suffix: &str) -> String {
    if !existing.contains(&name) {
        return name.to_string();
    }
    let first = format!("{} ({})", name, copy_suffix);
    if !existing.contains(&first.as_str()) {
        return first;
    }
    let mut i = 2;
    loop {
        let candidate = format!("{} ({} {})", name, copy_suffix, i);
        if !existing.iter().any(|n| *n == candidate) {
            return candidate;
        }
        i += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_json_fence() {
        let raw = "```json\n{\"name\":\"x\"}\n```";
        assert_eq!(sanitize_json_input(raw), "{\"name\":\"x\"}");
    }

    #[test]
    fn sanitize_strips_bare_fence() {
        let raw = "```\n{\"name\":\"x\"}\n```";
        assert_eq!(sanitize_json_input(raw), "{\"name\":\"x\"}");
    }

    #[test]
    fn sanitize_handles_no_fence() {
        assert_eq!(sanitize_json_input("  {\"x\":1}  "), "{\"x\":1}");
    }

    #[test]
    fn parse_rejects_wrong_schema_version() {
        let raw = r#"{"schema_version":99,"name":"x","categories":[{"name":"c","weight":100}]}"#;
        assert!(matches!(
            parse(raw),
            Err(ImportError::UnsupportedSchema(99))
        ));
    }

    #[test]
    fn parse_rejects_empty_name() {
        let raw = r#"{"name":"  ","categories":[{"name":"c","weight":100}]}"#;
        assert!(matches!(parse(raw), Err(ImportError::EmptyName)));
    }

    #[test]
    fn parse_rejects_no_categories() {
        let raw = r#"{"name":"x","categories":[]}"#;
        assert!(matches!(parse(raw), Err(ImportError::NoCategories)));
    }

    #[test]
    fn unique_name_appends_copy_when_taken() {
        let existing = vec!["Algebra"];
        assert_eq!(
            unique_name("Algebra", &existing, "copia"),
            "Algebra (copia)"
        );
    }

    #[test]
    fn unique_name_keeps_original_when_free() {
        let existing: Vec<&str> = vec![];
        assert_eq!(unique_name("Algebra", &existing, "copia"), "Algebra");
    }

    #[test]
    fn unique_name_increments_when_copy_taken_too() {
        let existing = vec!["Algebra", "Algebra (copia)"];
        assert_eq!(
            unique_name("Algebra", &existing, "copia"),
            "Algebra (copia 2)"
        );
    }

    #[test]
    fn to_course_reads_credits() {
        let raw = r#"{"schema_version":1,"name":"Math","credits":10,
            "categories":[{"name":"C","weight":100}]}"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copy");
        assert_eq!(course.credits, Some(10));
    }

    #[test]
    fn to_course_treats_missing_or_zero_credits_as_none() {
        for raw in [
            r#"{"schema_version":1,"name":"Math","categories":[{"name":"C","weight":100}]}"#,
            r#"{"schema_version":1,"name":"Math","credits":0,"categories":[{"name":"C","weight":100}]}"#,
        ] {
            let schema = parse(raw).unwrap();
            assert!(to_course(&schema, &[], "copy").credits.is_none());
        }
    }

    #[test]
    fn to_course_reads_minimum_rules_and_actions() {
        let raw = r#"{"schema_version":1,"name":"Math","categories":[{
            "name":"C","weight":100,
            "minimum_average":50,"on_minimum_not_met":"requires_global",
            "minimum_per_evaluation":30,"on_min_per_eval_not_met":"fail_course",
            "minimum_one_eval":60,"on_min_one_eval_not_met":"final_equals_average"
        }]}"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copy");
        let rules = &course.categories[0].rules;

        assert_eq!(rules.minimum_average, Some(50.0));
        assert_eq!(
            rules.on_minimum_not_met,
            MinimumNotMetAction::RequiresGlobal
        );
        assert_eq!(rules.minimum_per_evaluation, Some(30.0));
        assert_eq!(
            rules.on_min_per_eval_not_met,
            MinimumNotMetAction::FailCourse
        );
        assert_eq!(rules.minimum_one_eval, Some(60.0));
        assert_eq!(
            rules.on_min_one_eval_not_met,
            MinimumNotMetAction::FinalEqualsAverage
        );
    }

    #[test]
    fn unknown_action_falls_back_instead_of_failing_the_import() {
        let raw = r#"{"schema_version":1,"name":"Math","categories":[{
            "name":"C","weight":100,"minimum_average":50,
            "on_minimum_not_met":"explode"}]}"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copy");
        assert_eq!(
            course.categories[0].rules.on_minimum_not_met,
            MinimumNotMetAction::FinalEqualsAverage
        );
    }

    #[test]
    fn to_course_reads_caps_attendance_and_prerequisites() {
        let raw = r#"{"schema_version":1,"name":"LabCom",
            "attendance":{"required_percent":85,"if_not_met":"fails_course"},
            "global_exam":{"policy":"weighted","semester_weight":0.7,"global_weight":0.3,
                "only_if_category_below":{"category":"Informes","below_average":60},
                "cap_if_passed":55,"cap_if_failed":54},
            "categories":[
              {"name":"Informes","weight":60},
              {"name":"Controles","weight":40,"minimum_average":51,
               "on_minimum_not_met":"cap_final_grade","cap_final_grade":54,
               "requires_categories":["Informes"]}
            ]}"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copy");

        assert_eq!(course.attendance.required_percent, Some(85.0));
        assert_eq!(course.attendance.action, AttendanceAction::FailCourse);

        assert_eq!(course.global_outcome.cap_if_passed, Some(55.0));
        assert_eq!(course.global_outcome.cap_if_failed, Some(54.0));
        let threshold = course.global_eligibility.only_if_category_below.unwrap();
        assert_eq!(threshold.category_idx, 0, "resolved by category name");
        assert!((threshold.average - 60.0).abs() < 0.01);

        let controls = &course.categories[1];
        assert_eq!(
            controls.rules.on_minimum_not_met,
            MinimumNotMetAction::CapFinalGrade
        );
        assert_eq!(controls.rules.cap_final_grade, Some(54.0));
        assert_eq!(controls.rules.requires_categories, vec![0]);
    }

    #[test]
    fn unknown_category_names_in_prerequisites_are_dropped() {
        let raw = r#"{"schema_version":1,"name":"X","categories":[
            {"name":"A","weight":100,"requires_categories":["Ghost"]}]}"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copy");
        assert!(course.categories[0].rules.requires_categories.is_empty());
    }

    #[test]
    fn every_action_field_offers_every_action() {
        // A list that omits an action teaches the AI that action is invalid
        // there. cap_final_grade was once offered only on the one-eval rule,
        // the single rule real syllabi do not use it for.
        for prompt in [crate::i18n::EN.import_prompt, crate::i18n::ES.import_prompt] {
            for field in [
                "on_minimum_not_met",
                "on_min_per_eval_not_met",
                "on_min_one_eval_not_met",
            ] {
                let declaration = prompt
                    .lines()
                    .find(|l| l.trim_start().starts_with(&format!("\"{field}\"")))
                    .unwrap_or_else(|| panic!("{field} is not declared in the schema"));
                for action in [
                    "final_equals_average",
                    "requires_global",
                    "fail_course",
                    "cap_final_grade",
                ] {
                    assert!(
                        declaration.contains(action),
                        "{field} does not offer {action}"
                    );
                }
            }
        }
    }

    #[test]
    fn prompt_states_the_grade_scale_and_how_to_convert() {
        // Without this a 1-7 syllabus produces numbers Kalk reads as 0-100.
        for prompt in [crate::i18n::EN.import_prompt, crate::i18n::ES.import_prompt] {
            assert!(prompt.contains("0-100"), "the grade scale is never stated");
            assert!(prompt.contains("1-7"), "no conversion guidance for 1-7");
        }
    }

    #[test]
    fn prompt_shows_a_worked_example_of_every_hard_rule() {
        // Naming a field in the prose is not enough: the AI imitates the
        // worked examples hardest, and a field it only ever sees as null is a
        // field it will keep emitting as null.
        for prompt in [crate::i18n::EN.import_prompt, crate::i18n::ES.import_prompt] {
            for populated in [
                r#""cap_final_grade":54"#,
                r#""on_minimum_not_met":"cap_final_grade""#,
                r#""on_min_per_eval_not_met":"requires_global""#,
                r#""on_min_one_eval_not_met":"fail_course""#,
                r#""requires_categories":["Informes"]"#,
                r#""only_if_category_below":{"#,
                r#""cap_if_passed":55"#,
                r#""cap_if_failed":54"#,
                r#""if_not_met":"fails_course""#,
                r#""required_percent":85"#,
                r#""averaging_method":"geometric""#,
                r#""weighted_evaluations":true"#,
                r#""round_before_weighting":true"#,
            ] {
                assert!(
                    prompt.contains(populated),
                    "no worked example for {populated}"
                );
            }
        }
    }

    /// The complete JSON examples of a prompt, one per line.
    fn examples(prompt: &str) -> Vec<&str> {
        prompt
            .lines()
            .filter(|line| line.starts_with(r#"{"schema_version""#))
            .collect()
    }

    /// Every key in `value`, however deep.
    fn keys(value: &serde_json::Value) -> std::collections::BTreeSet<String> {
        use serde_json::Value;
        match value {
            Value::Object(map) => map
                .iter()
                .flat_map(|(key, value)| std::iter::once(key.clone()).chain(keys(value)))
                .collect(),
            Value::Array(items) => items.iter().flat_map(keys).collect(),
            _ => Default::default(),
        }
    }

    #[test]
    fn prompt_and_schema_have_exactly_the_same_fields() {
        // The prompt is the only thing that makes the AI emit a field, so one
        // that never reaches it is a silent dead end; and one it invents is
        // discarded just as silently. The fields come from the schema itself,
        // so a new one fails here until the prompt explains it.
        for prompt in [crate::i18n::EN.import_prompt, crate::i18n::ES.import_prompt] {
            let mut known = std::collections::BTreeSet::new();
            for example in examples(prompt) {
                let schema = parse(example).unwrap();
                known.extend(keys(&serde_json::to_value(&schema).unwrap()));
            }
            let shape = &prompt[..prompt
                .find("EJEMPLO 1")
                .or(prompt.find("EXAMPLE 1"))
                .unwrap()];
            for field in &known {
                let mentions = shape.matches(&format!("\"{field}\"")).count();
                assert!(mentions > 0, "{field} is not in the shape");
                let obvious = [
                    "schema_version",
                    "name",
                    "categories",
                    "category",
                    "attendance",
                    "global_exam",
                ];
                if !obvious.contains(&field.as_str()) {
                    let explained = shape.matches(field.as_str()).count();
                    assert!(explained > 1, "{field} is never explained");
                }
            }
            for example in examples(prompt) {
                let written = keys(&serde_json::from_str(example).unwrap());
                let unknown: Vec<_> = written.difference(&known).collect();
                assert!(unknown.is_empty(), "invented fields: {unknown:?}");
            }
        }
    }

    #[test]
    fn prompt_examples_follow_their_own_rules() {
        // An AI copies the examples more faithfully than the instructions.
        for prompt in [crate::i18n::EN.import_prompt, crate::i18n::ES.import_prompt] {
            assert_eq!(examples(prompt).len(), 3);
            for example in examples(prompt) {
                let schema = parse(example).unwrap();
                assert!((total_weight(&schema) - 100.0).abs() < 0.01);
                let course = to_course(&schema, &[], "copy");
                for (category, imported) in course.categories.iter().zip(&schema.categories) {
                    if category.rules.weighted_evaluations {
                        let total = category.total_eval_weight();
                        assert!((total - 100.0).abs() < 0.01, "{}", category.name);
                    }
                    let actions = [
                        category.rules.on_minimum_not_met,
                        category.rules.on_min_per_eval_not_met,
                        category.rules.on_min_one_eval_not_met,
                    ];
                    if actions.contains(&MinimumNotMetAction::CapFinalGrade) {
                        assert!(category.rules.cap_final_grade < Some(schema.passing_grade));
                    }
                    let named = imported.requires_categories.len();
                    assert_eq!(category.rules.requires_categories.len(), named);
                }
                let global = schema.global_exam.unwrap();
                assert_eq!(
                    global.replaces_in_category.is_some(),
                    course.global_target_category.is_some()
                );
            }
        }
    }

    #[test]
    fn category_names_match_despite_case_and_spaces() {
        let raw = r#"{"name":"X","categories":[{"name":"Labs","weight":40},
            {"name":"Pruebas","weight":60}],
            "global_exam":{"policy":"replaces_worst","replaces_in_category":" pruebas "}}"#;
        let course = to_course(&parse(raw).unwrap(), &[], "copy");
        assert_eq!(course.global_target_category, Some(1));
    }

    #[test]
    fn json_is_found_inside_a_chatty_answer() {
        let raw = "Claro, aquí está:\n```json\n{\"name\":\"X\",\"categories\":[{\"name\":\"A\",\"weight\":100}]}\n```\n¡Éxito!";
        assert_eq!(parse(raw).unwrap().name, "X");
        assert_eq!(sanitize_json_input("  no json  "), "no json");
    }

    #[test]
    fn to_course_produces_categories_with_rules() {
        let raw = r#"{
            "schema_version": 1,
            "name": "Test",
            "passing_grade": 55,
            "categories": [
                {
                    "name": "Controles",
                    "weight": 40,
                    "drop_lowest": 1,
                    "evaluations": [
                        {"name": "C1"},
                        {"name": "C2"}
                    ]
                }
            ]
        }"#;
        let schema = parse(raw).unwrap();
        let course = to_course(&schema, &[], "copia");
        assert_eq!(course.name, "Test");
        assert_eq!(course.categories.len(), 1);
        assert_eq!(course.categories[0].rules.drop_lowest, 1);
        assert_eq!(course.categories[0].evaluations.len(), 2);
    }

    #[test]
    fn another_scale_is_refused_instead_of_misjudged() {
        let raw = r#"{"schema_version":1,"name":"Calculo","passing_grade":4,
            "categories":[{"name":"C","weight":100}]}"#;
        assert!(matches!(parse(raw), Err(ImportError::UnsupportedScale(_))));
    }

    #[test]
    fn global_weights_given_as_percentages_become_fractions() {
        let raw = r#"{"schema_version":1,"name":"Math",
            "global_exam":{"policy":"weighted","semester_weight":70,"global_weight":30},
            "categories":[{"name":"C","weight":100}]}"#;
        let course = to_course(&parse(raw).unwrap(), &[], "copy");
        match course.global_policy {
            GlobalExamPolicy::Weighted {
                semester_weight,
                global_weight,
            } => {
                assert!((semester_weight - 0.7).abs() < 1e-9);
                assert!((global_weight - 0.3).abs() < 1e-9);
            }
            other => panic!("expected a weighted global, got {other:?}"),
        }
    }

    #[test]
    fn out_of_range_grades_and_weights_are_clamped() {
        let raw = r#"{"schema_version":1,"name":"Math","categories":[
            {"name":"C","weight":-10,"weighted_evaluations":true,
             "evaluations":[{"name":"E","grade":130,"weight":250}]}]}"#;
        let course = to_course(&parse(raw).unwrap(), &[], "copy");
        let cat = &course.categories[0];
        assert_eq!(cat.weight, 0.0);
        assert_eq!(cat.evaluations[0].grade, Some(100.0));
        assert_eq!(cat.evaluations[0].weight, Some(100.0));
    }
}
