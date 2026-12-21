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

//! English translation table.

use super::Messages;

/// English messages.
pub const EN: Messages = Messages {
    search_title: "Find",
    search_query: "Search names",
    search_empty: "No matches. Try fewer letters.",
    search_open: "Find course or evaluation",
    // Panel titles
    courses: "Courses",

    // Course panel
    empty_courses: "Start with your first course",
    empty_courses_detail: "From a template, from scratch or with AI",
    empty_categories: "No categories in this course yet",
    no_grades_yet: "No grades yet",
    passed: "PASSED",
    failed: "FAILED",
    current: "Current",
    need: "Need",
    cannot_pass: "Cannot pass",
    no_evaluations: "No evaluations",

    // Weight validation
    weights_ok: "OK",
    header_weights: "Weights",
    weights_warning: "Only",
    weights_error: "Err:",
    no_categories: "No categories",

    // Footer / Keybindings
    quit: "Quit",
    new: "New Course",
    new_category: "New Category",
    new_eval: "New Evaluation",
    edit: "Edit",
    delete: "Delete",
    save_as_template: "Save Template",
    balance: "Balance Weights",
    yank: "Copy",
    paste: "Paste",
    bulk_add: "Add Many",
    select: "Select",
    confirm: "Confirm",
    cancel: "Cancel",
    next_field: "Next field",
    change_language: "Language",
    enter_global: "Enter Global Grade",
    jump_first_last: "First / Last",

    // Popups
    select_course_template: "Select Course Template",
    new_course: "New Course",
    edit_course: "Edit Course",
    new_category_title: "New Category",
    edit_category: "Edit Category",
    new_evaluation: "New Evaluation",
    edit_evaluation: "Edit Evaluation",
    confirm_delete: "Confirm Delete",
    delete_course_question: "Delete this course?",
    delete_category_question: "Delete this category?",
    delete_evaluation_question: "Delete this evaluation?",
    delete_course_warning: "All categories and evaluations will be lost.",
    delete_category_warning: "All evaluations in this category will be lost.",
    delete_evaluation_warning: "You can undo this afterwards.",
    save_as_template_title: "Save as Template",
    delete_template: "Delete Template",
    delete_template_question: "Delete",
    action_cannot_be_undone: "This action cannot be undone.",
    select_language: "Select Language",
    bulk_add_title: "Bulk Add Evaluations",
    bulk_add_hint: "Creates Name 1, Name 2, ... Name N",
    bulk_add_count: "Count",

    // Form labels
    name: "Name",
    passing_grade: "Passing Grade (0-100)",
    weight: "Weight % (e.g., 80)",
    grade: "Grade (0-100)",
    template_name: "Template Name",
    description: "Description",
    current_total: "Current total",
    will_save_categories: "Will save categories from",
    need_to_pass: "To pass",

    // Template category names
    tpl_exam: "Exam",
    tpl_quiz: "Quiz",
    tpl_homework: "Homework",
    tpl_lab: "Lab",
    tpl_project: "Project",
    tpl_assessment: "Assessment",

    // Template names and descriptions
    tpl_exam_quiz_80_20: "Exams + Quizzes (80/20)",
    tpl_exam_quiz_80_20_desc: "3 Exams (80%) + 3 Quizzes (20%)",
    tpl_exam_quiz_70_30: "Exams + Quizzes (70/30)",
    tpl_exam_quiz_70_30_desc: "3 Exams (70%) + 3 Quizzes (30%)",
    tpl_exam_homework_quiz: "Exams + Homework + Quizzes",
    tpl_exam_homework_quiz_desc: "3 Exams (60%) + 4 Homework (25%) + 3 Quizzes (15%)",
    tpl_exam_labs: "Exams + Labs",
    tpl_exam_labs_desc: "3 Exams (70%) + 6 Labs (30%)",
    tpl_project_exams: "Project + Exams",
    tpl_project_exams_desc: "Project (40%) + 2 Exams (60%)",
    tpl_exams_only: "Exams Only",
    tpl_exams_only_desc: "3 Exams (100%)",
    tpl_continuous: "Continuous Assessment",
    tpl_continuous_desc: "10 Weekly assessments (100%)",
    tpl_custom: "Custom (Empty)",
    tpl_custom_desc: "Start with no categories - add your own",

    // Status messages
    save_error: "Error: Failed to save data",
    save_template_error: "Error: Failed to save templates",
    config_save_error: "Error: Failed to save config",
    load_error: "Error: data.json could not be read.",
    load_error_newer: "Error: data.json comes from a newer Kalk; update Kalk.",
    load_error_copied_to: "A copy was saved to",
    save_blocked: "Nothing will be saved this session, to protect the existing data.json.",
    load_template_error: "Warning: Failed to load templates",
    config_load_warning: "Warning: Failed to load config, using defaults",

    // Misc
    unknown: "Unknown",
    empty_template_desc: "Empty template",
    template_suffix: "Template",

    // Category rules labels
    advanced_rules: "Advanced Rules",
    advanced_rules_show: "Show rules",
    advanced_rules_hide: "Hide rules",
    drop_lowest: "Drop Lowest",
    averaging_method: "Average Method",
    averaging_arithmetic: "Arithmetic",
    averaging_geometric: "Geometric",
    minimum_average: "Min. Average",
    on_minimum_not_met: "If Not Met",
    action_final_equals_avg: "Final = Category Avg",
    action_requires_global: "Requires Global",
    action_fail_course: "Fail Course",
    minimum_per_evaluation: "Min. Per Eval",
    minimum_one_eval: "Min. One Eval ≥",
    cap_final_grade: "Final Grade Cap",
    round_before_weighting: "Round Category",
    weighted_evaluations: "Weighted Evals",
    eval_weight: "Eval Weight %",
    yes: "Yes",
    no: "No",

    // Field help descriptions
    help_toggle: "Help",
    help_name: "Category label (e.g. Exams, Quizzes, Labs).",
    help_weight: "How much this category counts toward the final grade (0-100%).",
    help_drop_lowest: "Discard the N worst grades before averaging. 0 = keep all.",
    help_averaging_method: "Arithmetic = normal average. Geometric = root-product average (useful for multiplicative grading).",
    help_on_min_not_met: "What happens when the minimum average is not reached. Final=Avg means the course grade equals this category average. Requires Global means you must take a global exam. Fail Course means the course is automatically failed.",
    help_minimum_average: "Minimum average required in this category (e.g. 55). Leave empty for none.",
    help_min_per_eval: "Minimum grade required on each individual evaluation. Leave empty for none.",
    help_min_one_eval: "At least one graded evaluation must reach this grade (e.g. 50). If none does, the 'If Not Met' action triggers. Leave empty for none.",
    help_cap_final_grade: "Ceiling the course's final grade cannot exceed. Applied when an 'If Not Met' action is 'Caps the final grade'. Leave empty for none.",
    help_round_before_weighting: "Round the category average before applying weight. Useful when the university rounds per category.",
    help_weighted_evaluations: "When enabled, each evaluation has its own weight (must sum to 100%). Useful when a category has sub-components with different weights (e.g. report 40%, presentation 60%).",
    help_passing_grade: "Minimum grade to pass the course (0-100). Default is 55. Grades are rounded: 54.5 rounds up to 55 (pass).",
    help_global_policy: "The global exam replaces the worst grade in the failing category. Everything is recalculated. The grade can go up or down.",
    help_global_weights: "Final = semester grade * W1 + global grade * W2. They should add up to 100 (e.g. 70 + 30).",
    help_global_eligibility: "Minimum grade required to be eligible for the global exam. Leave empty for no restriction (anyone can take it).",

    // Status indicators for rules
    rules_active: "Rules",
    minimum_not_met: "below minimum",
    grade_capped_by: "capped by",
    dropped: "dropped",
    eval_below_min: "Below min",
    eval_weights_ok: "Eval weights: 100%",
    eval_weights_warning: "Eval weights: only",
    eval_weights_error: "Eval weights err:",

    // Global exam
    global_exam: "Global Exam",
    global_policy: "Global Exam",
    global_policy_none: "No Global",
    global_policy_weighted: "Weighted",
    global_policy_replaces: "Replaces Worst",
    global_semester_weight: "Semester Weight % (e.g. 70)",
    global_exam_weight: "Global Weight % (e.g. 30)",
    global_min_grade: "Min Grade for Global",
    global_grade: "Global Grade",
    global_result: "After global",
    global_no_policy: "No global available",

    // Settings
    settings: "Settings",
    settings_nerd_fonts: "Nerd Font Icons",
    settings_nerd_fonts_desc: "Use Nerd Font glyphs (requires a patched font)",
    settings_language: "Language",
    settings_language_desc: "Choose the language used throughout Kalk.",
    settings_animations: "Animations",
    settings_animations_desc: "Animate grade changes, dialogs and screens.",
    settings_mouse_scroll: "Mouse Wheel Scroll",
    settings_mouse_scroll_desc: "Scroll lists with the mouse wheel; capture blocks the terminal's own text selection.",
    enabled: "Enabled",
    disabled: "Disabled",
    toggle: "Toggle",
    yanked_eval: "Evaluation copied",
    pasted_eval: "Evaluation pasted",
    no_eval_to_yank: "No evaluation to copy",
    no_eval_in_clipboard: "Nothing to paste (copy first with y)",
    bulk_added_evals: "evaluations added",

    // Undo / redo
    undo: "Undo",
    redo: "Redo",
    undo_done: "Undone",
    redo_done: "Redone",
    nothing_to_undo: "Nothing to undo",
    nothing_to_redo: "Nothing to redo",

    // Delete impact
    eval_singular: "evaluation",
    eval_plural: "evaluations",
    category_singular: "category",
    category_plural: "categories",

    // Help overlay
    help_title: "Keyboard Shortcuts",
    help_close_hint: "Close",
    help_open: "Help",
    help_group_global: "Global",
    help_group_navigation: "Navigation",
    help_group_editing: "Edit",
    help_group_actions: "Actions",
    help_group_view: "View & Settings",
    help_cycle_focus: "Cycle panel",
    help_focus_lr: "Panel left / right",
    help_move_updown: "Move up / down",
    help_close_popup: "Close popup / cancel",
    help_new_generic: "New course, or evaluation in this category",
    help_edit_selected: "Edit selected item",
    help_quick_grade: "Type a grade directly",
    help_delete_selected: "Delete selected item",

    // AI import wizard
    tpl_ai: "Create with AI",
    tpl_ai_desc: "Generate from a syllabus PDF/image via ChatGPT, Claude, etc.",
    import_step1_title: "Step 1 of 3 — Copy the AI prompt",
    import_step1_hint: "Copy this prompt and paste it into your AI of choice along with the syllabus PDF or image. The AI will return a JSON blob you'll paste in step 2.",
    import_step1_copy: "Copy",
    import_step1_copied: "Copied to clipboard",
    import_step1_next: "Continue",
    import_step1_fullscreen: "Fullscreen",
    import_step1_fullscreen_exit: "Back",
    import_step2_title: "Step 2 of 3 — Paste the AI response",
    import_validate: "Preview JSON",
    import_step2_hint: "Paste JSON here or drop a shared course file. You can edit errors before previewing.",
    import_step2_back: "Back",
    import_step3_title: "Step 3 of 3 — Confirm import",
    import_step3_total_weight: "Total weight",
    import_step3_evaluations: "evaluations",
    import_step3_save_as_template: "Save as template",
    import_step3_confirm: "Import",
    import_warning_weight_not_100: "Category weights do not sum to 100%",
    import_err_invalid_json: "Invalid JSON",
    import_err_schema_version: "Unsupported schema version:",
    import_err_empty_name: "Course name is required",
    import_err_no_categories: "At least one category is required",
    import_err_unsupported_scale: "Kalk only works on a 0-100 scale; ask the AI to convert the grades. Passing grade received",
    import_imported_ok: "Course imported",
    import_saved_template: "Saved as a user template",
    import_copy_suffix: "copy",
    import_renamed_to: "Renamed to",
    import_prompt: r#"You are helping a student import a course syllabus into Kalk, a grade tracker that works out what they need to pass.

The student will attach a PDF, an image or the text of the syllabus. Read all of it, footnotes and regulations included: the rules that fail people tend to be there. Extract how the final grade is calculated.

Respond with ONLY a JSON object of this shape:

{
  "schema_version": 1,
  "name": "<course name>",
  "passing_grade": <0..100, default 55>,
  "credits": <integer or null>,
  "attendance": {
    "required_percent": <0..100 or null>,
    "if_not_met": "<warn_only | fails_course>"
  },
  "global_exam": {
    "policy": "<none | weighted | replaces_worst>",
    "semester_weight": <0..1 if policy is weighted, else null>,
    "global_weight":   <0..1 if policy is weighted, else null>,
    "replaces_in_category": "<category name if policy is replaces_worst>" | null,
    "min_grade":       <0..100 or null>,
    "only_if_category_below": { "category": "<category name>", "below_average": <0..100> } | null,
    "cap_if_passed": <0..100 or null>,
    "cap_if_failed": <0..100 or null>
  },
  "categories": [
    {
      "name": "<category name>",
      "weight": <0..100, percentage of the final grade>,
      "drop_lowest": <integer, default 0>,
      "minimum_average": <0..100 or null>,
      "minimum_per_evaluation": <0..100 or null>,
      "minimum_one_eval": <0..100 or null>,
      "on_minimum_not_met":          "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "on_min_per_eval_not_met":     "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "on_min_one_eval_not_met":     "<final_equals_average | requires_global | fail_course | cap_final_grade>",
      "cap_final_grade": <0..100 or null>,
      "requires_categories": ["<category name>", ...],
      "weighted_evaluations": <true | false>,
      "averaging_method": "<arithmetic | geometric>",
      "round_before_weighting": <true | false>,
      "evaluations": [
        { "name": "<name>", "grade": <0..100 or null>, "weight": <0..100 or null> }
      ]
    }
  ],
  "notes": ["<warning for the student>", ...]
}

OUTPUT
- The JSON alone: no code fences, comments, or text before or after it.
- Numbers go without quotes or "%", with a decimal point: 62.5.
- Use null for what the syllabus does not say. Never guess silently: if you had
  to assume something, say so in "notes".
- Keep names in the language of the syllabus. When a field names a category,
  write it exactly like its "name".
- Do not add fields: anything outside this schema is discarded.

SCALE
- Everything in Kalk runs 0-100. If the syllabus uses another scale, convert
  EVERY grade it mentions: the passing one, minimums, caps and thresholds. Do
  not convert weights or attendance.
  * 1-7 to 0-100: (grade - 1) / 6 * 100. So 4.0 is 50, 5.5 is 75 and a minimum
    of 3.5 is 41.67.
  * 0-10: multiply by 10. 0-20: multiply by 5.
  * Letters have no faithful conversion: use 55 for "passing_grade", leave
    grades null and say so in "notes".
- "passing_grade" is 55 when the syllabus does not say what passes.
- "grade" is a grade the student already has. It is almost always null.

CATEGORIES AND WEIGHTS
- A category groups evaluations that share a weight and rules: "Midterms" 70%,
  "Quizzes" 30%. Category weights add up to 100.
- When every evaluation in a category weighs the same, "weighted_evaluations"
  is false and each "weight" is null.
- When they differ, "weighted_evaluations" is true and each "weight" is the
  percentage WITHIN the category. They add up to 100 among themselves.
- Many syllabi give each evaluation's weight in the whole course. Convert it:
  "M1 20%, M2 20%, M3 30%, Project 30%" is the category "Midterms" at 70 with
  evaluations of 28.57, 28.57 and 42.86, plus "Project" at 30.
- For groups inside groups, multiply: "Lectures 80% (midterms 75%, quizzes
  25%), Lab 20%" is Midterms 60, Quizzes 20 and Lab 20.
- When the syllabus says how many evaluations there are, create them all: "M1",
  "M2", "Quiz 1", "Lab 1". When it does not, leave "evaluations" as [] and say
  so.
- If the weights in the syllabus do not add up to 100, copy them as they are and
  say so.
- "drop_lowest": how many of the worst grades are dropped. It has no effect
  together with "weighted_evaluations".
- "averaging_method": "geometric" only if the syllabus asks for a geometric
  mean.
- "round_before_weighting": true when the category average is rounded to a whole
  number before its weight is applied.

MINIMUMS
A minimum is something to meet apart from the average. There are three, each
with its consequence:
- "minimum_average" with "on_minimum_not_met": the category average.
- "minimum_per_evaluation" with "on_min_per_eval_not_met": EVERY evaluation.
- "minimum_one_eval" with "on_min_one_eval_not_met": AT LEAST ONE evaluation.

Reaching a minimum meets it. "If the average is 50 or less" is broken by a 50,
so the minimum is 51.

In Kalk, breaking a minimum always fails the course, unless the global exam can
be taken. The consequence says with which grade:
- "final_equals_average": the final grade is that category's average.
- "cap_final_grade": the final grade is the calculated one, but no higher than
  the "cap_final_grade" field, which is required in this case.
- "requires_global": the student has to sit the global exam.
- "fail_course": fails with a 0.

How to choose, with 55 to pass:
- "If midterms average under 45, that average is the final grade":
  minimum_average 45, on_minimum_not_met "final_equals_average".
- "Whoever does not meet it fails with 54", or "fails" with no grade given:
  "cap_final_grade", with cap_final_grade at 54, a point below passing.
- "Must average 50 or sit the global": "requires_global".
- "Fails with the lowest grade" or "with 0": "fail_course".
Without a minimum, leave its value null and its consequence as
"final_equals_average": it has no effect.

GLOBAL EXAM
The one taken only by those who did not pass on their semester grades: a global,
recovery or resit exam. An exam everyone takes does NOT go here: it is one more
category, with its weight.
- "policy":
  * "none": there is none.
  * "weighted": final grade = semester * semester_weight + global *
    global_weight. They are fractions adding up to 1: 0.7 and 0.3.
  * "replaces_worst": it replaces the worst grade of the category named in
    "replaces_in_category".
- "min_grade": semester grade needed to be allowed to sit it.
- "only_if_category_below": only for those averaging under "below_average" in
  that category.
- "cap_if_passed" and "cap_if_failed": highest course grade after passing or
  failing that exam. "Passing the resit gives a 55" is cap_if_passed 55.
- With exemptions ("70 or more skips the exam"), the exam is a normal category
  and the exemption goes in "notes".

OTHER DETAILS
- "credits": the course's credits (SCT, ECTS or whatever the university uses), as
  a whole number.
- "required_percent": minimum attendance. "if_not_met" is "fails_course" when
  missing it fails the course, and "warn_only" when it is only mentioned.
- "requires_categories": categories to complete before this one may be taken. It
  changes no grade: Kalk only shows it.

WHAT DOES NOT FIT
If a rule cannot be expressed, use the closest option that is not more
optimistic than the real one, and explain it in "notes" in a sentence. Bonus
points, exemptions, make-up tests and anything you assumed go there. With
nothing to say, "notes" is [].

CHECK BEFORE ANSWERING
1. Category weights add up to 100.
2. Where "weighted_evaluations" is true, the weights of its evaluations add up
   to 100.
3. Every minimum has the consequence the syllabus gives it, and every
   "cap_final_grade" consequence has its value.
4. Every grade, minimum and cap is on the 0-100 scale.
5. Whatever you assumed or could not fit is in "notes".

EXAMPLE 1. "Three midterms (70%) and quizzes (30%), dropping the worst. Whoever does not pass may sit a global worth 30%."
{"schema_version":1,"name":"Calculus 1","passing_grade":55,"credits":5,"attendance":{"required_percent":null,"if_not_met":"warn_only"},"global_exam":{"policy":"weighted","semester_weight":0.7,"global_weight":0.3,"replaces_in_category":null,"min_grade":null,"only_if_category_below":null,"cap_if_passed":null,"cap_if_failed":null},"categories":[{"name":"Midterms","weight":70,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"M1","grade":null,"weight":null},{"name":"M2","grade":null,"weight":null},{"name":"M3","grade":null,"weight":null}]},{"name":"Quizzes","weight":30,"drop_lowest":1,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[]}],"notes":["The syllabus does not say how many quizzes there are: add them in Kalk."]}

EXAMPLE 2. A course with the harder rules. Each minimum travels with its consequence.
{"schema_version":1,"name":"Laboratorio de Comunicaciones","passing_grade":55,"credits":3,"attendance":{"required_percent":85,"if_not_met":"fails_course"},"global_exam":{"policy":"weighted","semester_weight":0.7,"global_weight":0.3,"replaces_in_category":null,"min_grade":40,"only_if_category_below":{"category":"Informes","below_average":60},"cap_if_passed":55,"cap_if_failed":54},"categories":[{"name":"Informes","weight":60,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":40,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"requires_global","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":true,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"Informe 1","grade":72,"weight":20},{"name":"Informe 2","grade":null,"weight":40},{"name":"Informe 3","grade":null,"weight":40}]},{"name":"Controles","weight":40,"drop_lowest":0,"minimum_average":51,"minimum_per_evaluation":null,"minimum_one_eval":60,"on_minimum_not_met":"cap_final_grade","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"fail_course","cap_final_grade":54,"requires_categories":["Informes"],"weighted_evaluations":false,"averaging_method":"geometric","round_before_weighting":true,"evaluations":[{"name":"Q1","grade":48,"weight":null},{"name":"Q2","grade":null,"weight":null}]}],"notes":["Kalk cannot represent the bonus points for participation."]}

EXAMPLE 3. A 1-7 scale: "Tests 60% (T1 25%, T2 35%), workshop 40%. 4.0 passes. Averaging under 3.5 in tests fails the course. The resit replaces the worst test."
{"schema_version":1,"name":"General Physics","passing_grade":50,"credits":null,"attendance":{"required_percent":null,"if_not_met":"warn_only"},"global_exam":{"policy":"replaces_worst","semester_weight":null,"global_weight":null,"replaces_in_category":"Tests","min_grade":null,"only_if_category_below":null,"cap_if_passed":null,"cap_if_failed":null},"categories":[{"name":"Tests","weight":60,"drop_lowest":0,"minimum_average":41.67,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"cap_final_grade","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":49,"requires_categories":[],"weighted_evaluations":true,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"T1","grade":null,"weight":41.67},{"name":"T2","grade":null,"weight":58.33}]},{"name":"Workshop","weight":40,"drop_lowest":0,"minimum_average":null,"minimum_per_evaluation":null,"minimum_one_eval":null,"on_minimum_not_met":"final_equals_average","on_min_per_eval_not_met":"final_equals_average","on_min_one_eval_not_met":"final_equals_average","cap_final_grade":null,"requires_categories":[],"weighted_evaluations":false,"averaging_method":"arithmetic","round_before_weighting":false,"evaluations":[{"name":"Workshop","grade":null,"weight":null}]}],"notes":["Grades converted from the 1-7 scale: 4.0 is 50 here.","I assumed the workshop has a single grade."]}
"#,

    // Semesters
    semester_name_prefix: "Semester",
    unsupported_scale: "Kalk only supports the 0-100 scale for now. Convert your grades (1-7: (g-1)/6*100).",
    name_required: "The name cannot be empty.",
    percent_invalid: "Enter a number from 0 to 100.",
    count_invalid: "Enter a whole number.",
    bulk_count_invalid: "Enter a count of 1 or more.",
    import_requires_first: "Requires other categories first",
    attendance_title: "Attendance",
    attendance_total: "Classes held",
    attendance_missed: "Classes missed",
    attendance_required: "Minimum required %",
    attendance_if_not_met: "If not met",
    attendance_warn_only: "Warn only",
    attendance_fails_course: "Fails the course",
    attendance_untracked: "Not tracked",
    attendance_can_still_miss: "left to spare",
    attendance_open: "Attendance",
    action_cap_final_grade: "Caps the final grade",
    metric_ceiling: "Ceiling",
    home_start_with: "Start with",
    home_all_secured: "All secured. Breathe.",
    home_blank: "A blank semester: all to play for.",
    home_decided: "Nothing left to play for.",
    count_secured: "Secured",
    count_lost: "Lost",
    word_secured: "secured",
    in_the_global: "in the global",
    grade_short: "Grade",
    help_jump_category: "Previous / next category",
    eval_minimum: "each at least",
    list_start: "start",
    in_the_rest: "in the rest",
    in_the_undefined: "in what is not set up yet",
    in_each_open_and_global: "in each pending one and the global",
    not_needed: "not needed",
    with_grade: "With",
    minimum: "min.",
    import_notes: "Notes from the AI",
    global_only_below: "Only for whoever averages under",
    global_caps: "Highest grade with the global",
    metric_goal: "Goal",
    path_secured: "Passing even with zeros ahead",
    effort_on_track: "On track",
    effort_demanding: "Demanding, but possible",
    effort_steep: "Very hard, still possible",
    welcome_language_title: "Choose your language",
    welcome_fonts_title: "Nerd Font icons",
    welcome_fonts_question: "Do these icons display correctly?",
    welcome_fonts_hint: "Choose No if you see boxes or question marks.",
    welcome_yes: "Yes",
    welcome_no: "No",
    welcome_next: "Continue",
    welcome_start: "Start",
    welcome_back: "Back",
    metric_pending_word: "pending",
    metric_in_play: "In play",
    metric_in: "in",
    metric_in_each_open: "in each pending one",
    metric_lost: "lost",
    metric_more: "more",
    semester_manage: "New / Rename / Delete",
    home_open: "Home",
    metric_evaluations: "evaluations",
    metric_trend: "Trend",
    credits_label: "Credits (optional)",
    course_singular: "course",
    course_plural: "courses",
    semesters: "Semesters",
    semester_new: "New Semester",
    semester_rename: "Rename",
    semester_delete: "Delete Semester",
    semester_move: "Move",
    semester_open: "Open",
    semester_cannot_delete_last: "Cannot delete the only semester.",
    semester_delete_warning: "This deletes the semester and everything in it.",
    semester_name_label: "Semester name",
    home_no_courses: "No courses in this semester yet.",
    metric_average: "Average",
    metric_average_weighted: "by credits",
    metric_credits: "Credits",
    metric_credits_at_risk: "Credits at risk",
    metric_cumulative: "Cumulative",

    backup_export: "Export all",
    backup_import: "Import all",
    backup_manage: "Export / import everything (backup)",
    backup_path_label: "Backup file",
    backup_import_explain: "Type or paste the path of a kalk-backup file, or drag it into the terminal. Enter reads it before anything changes.",
    backup_read: "Read file",
    backup_replace: "Replace my data",
    backup_replace_warning: "This replaces every current semester. A copy of your current data is kept first, and Ctrl+Z in a semester also undoes it.",
    backup_semesters: "semesters",
    backup_templates: "templates",
    backup_exported_to: "Everything exported to",
    backup_imported: "Imported",
    backup_previous_kept_in: "Your previous data is in",
    backup_err_not_found: "Error: that file does not exist or cannot be read",
    backup_err_not_a_backup: "Error: that file is not a Kalk backup",
    backup_err_newer: "Error: that backup comes from a newer Kalk; update Kalk",
    backup_err_empty: "Error: that backup has no semesters",
    backup_err_no_home: "Error: could not find your home folder",
    backup_err_write: "Error: the backup could not be written",
    backup_err_safety_copy: "Error: could not copy your current data first, so nothing was replaced",
    simulation_badge: "WHAT IF",
    simulation_start: "Simulate",
    simulation_exit: "End simulation",
    simulation_started: "Simulation: change grades freely, nothing is saved",
    simulation_ended: "Simulation ended: your data is as it was",
    simulation_blocks: "End the simulation first: whatever you add now would be lost",
    share_course: "Share course (no grades)",
    share_saved_to: "Course shared without grades, saved to",
    share_copied: "Course copied to the clipboard without grades",
    share_err_write: "Error: the course could not be shared",
};
