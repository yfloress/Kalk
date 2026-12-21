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

use super::*;
use crate::app::Screen;
use crate::i18n::Language;
use crate::model::{Category, CategoryRules, Evaluation};
use ratatui::{Terminal, backend::TestBackend, buffer::Buffer, widgets::Widget};

fn render(app: &App, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| draw(frame, app, &Motion::default()))
        .unwrap();
    terminal.backend().buffer().clone()
}

fn row_text(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

#[test]
fn status_and_keybindings_remain_visible_on_main_and_home() {
    for screen in [Screen::Main, Screen::Home] {
        for language in [Language::English, Language::Spanish] {
            let app = App {
                screen: screen.clone(),
                language,
                use_nerd_fonts: false,
                status_message: Some("Visible warning".to_string()),
                ..Default::default()
            };
            for height in [9, 30] {
                let buffer = render(&app, 120, height);
                assert!(row_text(&buffer, height - 5).contains("Visible warning"));
                assert!(row_text(&buffer, height - 2).contains('?'));
            }
        }
    }
}

#[test]
fn short_terminals_prioritize_the_status_banner() {
    for screen in [Screen::Main, Screen::Home] {
        let app = App {
            screen,
            status_message: Some("Visible warning".to_string()),
            ..Default::default()
        };
        for height in [3, 5, 8] {
            let buffer = render(&app, 120, height);
            let footer = row_text(&buffer, height - 2);
            assert!(footer.contains("Visible warning"));
            assert!(!footer.contains('?'));
        }
    }
}

#[test]
fn overlays_keep_the_screen_they_were_opened_from() {
    for origin in [Screen::Main, Screen::Home] {
        for overlay in [Screen::Settings, Screen::SelectingLanguage, Screen::Help] {
            let mut app = App {
                screen: origin.clone(),
                use_nerd_fonts: false,
                ..Default::default()
            };
            let background = render(&app, 120, 48);
            match overlay {
                Screen::Settings => app.show_settings(),
                Screen::SelectingLanguage => app.show_language_popup(),
                Screen::Help => app.show_help(),
                _ => unreachable!(),
            }
            let buffer = render(&app, 120, 48);
            for y in 0..3 {
                for x in 0..16 {
                    assert_eq!(buffer[(x, y)], background[(x, y)]);
                }
            }
            assert_ne!(buffer, background);
        }
    }
}

#[test]
fn scrollbar_reaches_both_ends_of_the_track() {
    let thumb = ratatui::symbols::scrollbar::VERTICAL.thumb;
    for content_len in [11, 50] {
        let mut terminal = Terminal::new(TestBackend::new(1, 12)).unwrap();
        for position in [0, content_len - 10] {
            terminal
                .draw(|frame| {
                    helpers::draw_scrollbar(frame, frame.area(), content_len, 10, position);
                })
                .unwrap();
            let buffer = terminal.backend().buffer();
            if position == 0 {
                assert_eq!(buffer[(0, 0)].symbol(), thumb);
                assert_ne!(buffer[(0, 11)].symbol(), thumb);
            } else {
                assert_ne!(buffer[(0, 0)].symbol(), thumb);
                assert_eq!(buffer[(0, 11)].symbol(), thumb);
            }
        }
    }
}

#[test]
fn preview_scroll_accounts_for_wrapping_and_terminal_resize() {
    let mut course = Course::new("Preview".to_string(), 55.0);
    let mut category = Category::new("Category".to_string(), 100.0);
    category.evaluations = (0..30)
        .map(|i| Evaluation::new(format!("Evaluation {i}: {}", "界".repeat(60))))
        .collect();
    category
        .evaluations
        .push(Evaluation::new("LAST_EVAL".to_string()));
    course.categories.push(category);
    let mut app = App {
        screen: Screen::ImportPreview,
        import_parsed: Some(course),
        ..Default::default()
    };

    let narrow_limit = import_preview_max_scroll(&app, 50, 30);
    assert!(narrow_limit > import_preview_max_scroll(&app, 120, 30));
    app.import_scroll_preview(i32::MAX, narrow_limit);
    assert_eq!(app.import_preview_scroll, narrow_limit);
    let buffer = render(&app, 50, 30);
    assert!((0..30).any(|y| row_text(&buffer, y).contains("LAST_EVAL")));

    // Resize with the old offset still stored: rendering must clamp it too.
    let resized_limit = import_preview_max_scroll(&app, 160, 60);
    assert!(resized_limit < narrow_limit);
    let buffer = render(&app, 160, 60);
    assert!((0..60).any(|y| row_text(&buffer, y).contains("LAST_EVAL")));
    app.import_scroll_preview(-1, resized_limit);
    assert_eq!(app.import_preview_scroll, resized_limit.saturating_sub(1));

    app.import_scroll_preview(i32::MIN, resized_limit);
    assert_eq!(app.import_preview_scroll, 0);
    assert_eq!(import_preview_max_scroll(&app, 0, 0), 0);
}

#[test]
fn popup_surfaces_have_padding_and_a_clipped_native_shadow() {
    let t = theme();
    let mut buffer = Buffer::empty(Rect::new(0, 0, 24, 12));
    let area = Rect::new(3, 2, 16, 7);
    let popup = surfaces::popup_block("Dialog");
    assert_eq!(popup.inner(area).x, area.x + 2);
    popup.render(area, &mut buffer);
    assert_eq!(buffer[(5, 4)].bg, t.popup_bg);
    assert_eq!(buffer[(19, 5)].bg, t.shadow_bg);
    assert_eq!(buffer[(6, 9)].bg, t.shadow_bg);
    assert_eq!(buffer[(0, 0)], ratatui::buffer::Cell::default());

    for width in 0..5 {
        for height in 0..5 {
            let mut buffer = Buffer::empty(Rect::new(0, 0, width, height));
            surfaces::popup_block("Dialog").render(buffer.area, &mut buffer);
        }
    }
}

#[test]
fn settings_show_aligned_values_and_keep_the_cancel_hint() {
    for language in [Language::English, Language::Spanish] {
        for selected_setting in 0..4 {
            let app = App {
                screen: Screen::Settings,
                language,
                selected_setting,
                use_nerd_fonts: false,
                mouse_scroll: true,
                ..Default::default()
            };
            let buffer = render(&app, 100, 28);
            let lines: Vec<String> = (0..28).map(|y| row_text(&buffer, y)).collect();
            let text = lines.join("\n");
            assert!(text.contains(app.messages().settings_nerd_fonts));
            assert!(text.contains(app.messages().settings_mouse_scroll));
            assert!(text.contains(app.messages().settings_animations));
            assert!(text.contains("[ ]"));
            assert!(text.contains("[x]"));
            assert!(text.contains(app.language.display_name()));
            assert!(text.contains("Esc"));

            // The native table keeps the selected setting in view on resize.
            let buffer = render(&app, 40, 12);
            assert!((0..12).any(|y| row_text(&buffer, y).contains("Esc")));
        }
    }
}

#[test]
fn home_keeps_progress_numbers_and_course_grades_with_native_widgets() {
    let mut course = Course::new("Mechanics".to_string(), 55.0);
    let mut category = Category::new("Exams".to_string(), 100.0);
    category.evaluations = (0..4)
        .map(|i| Evaluation::new(format!("Exam {i}")))
        .collect();
    category.evaluations[0].grade = Some(80.0);
    course.categories.push(category);
    let mut app = App {
        screen: Screen::Home,
        ..Default::default()
    };
    app.courses_mut().push(course);
    for language in [Language::English, Language::Spanish] {
        app.language = language;
        let buffer = render(&app, 120, 36);
        let text = (0..36)
            .map(|y| row_text(&buffer, y))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("1/4"));
        assert!(text.contains("Mechanics"));
        assert!(text.contains("20.0"));
        assert!(text.contains("95.0"));
    }
}

#[test]
fn category_form_renders_every_combination_of_advanced_rules() {
    for language in [Language::English, Language::Spanish] {
        for mask in 0..8 {
            let rules = CategoryRules {
                minimum_average: (mask & 1 != 0).then_some(50.0),
                minimum_per_evaluation: (mask & 2 != 0).then_some(30.0),
                minimum_one_eval: (mask & 4 != 0).then_some(60.0),
                cap_final_grade: Some(54.0),
                round_before_weighting: true,
                weighted_evaluations: true,
                ..Default::default()
            };
            let mut course = Course::new("Course".to_string(), 55.0);
            course.categories.push(Category::with_rules(
                "Rules".to_string(),
                100.0,
                Vec::new(),
                rules,
            ));
            let mut app = App {
                language,
                selected_course: Some(0),
                selected_category: Some(0),
                use_nerd_fonts: false,
                ..Default::default()
            };
            app.courses_mut().push(course);
            app.start_edit_category();
            assert!(app.show_advanced_rules);
            assert_eq!(app.edit_cap_final_grade, "54");

            for height in [12, 24, 48, 80] {
                let buffer = render(&app, 100, height);
                if height == 80 {
                    let text = (0..height)
                        .map(|y| row_text(&buffer, y))
                        .collect::<Vec<_>>()
                        .join("\n");
                    assert!(text.contains(app.messages().cap_final_grade));
                    assert!(text.contains(app.messages().round_before_weighting));
                    assert!(text.contains(app.messages().weighted_evaluations));
                    assert!(text.contains("Enter"));
                    assert!(text.contains("Esc"));
                }
            }
        }
    }
}

#[test]
fn new_category_can_expand_and_collapse_advanced_rules() {
    let mut app = App {
        selected_course: Some(0),
        ..Default::default()
    };
    app.courses_mut()
        .push(Course::new("Course".to_string(), 55.0));
    app.start_new_category();
    for _ in 0..4 {
        render(&app, 80, 24);
        app.toggle_advanced_rules();
    }
}

#[test]
fn long_category_forms_keep_the_focused_field_and_hints_visible() {
    use crate::app::InputField;
    for language in [Language::English, Language::Spanish] {
        let mut app = App {
            screen: Screen::EditingCategory { is_new: true },
            language,
            show_advanced_rules: true,
            edit_min_average: "50".into(),
            edit_min_per_eval: "30".into(),
            edit_min_one_eval: "60".into(),
            edit_cap_final_grade: "54".into(),
            ..Default::default()
        };
        for height in [12, 24, 80] {
            for (field, label) in [
                (InputField::Name, app.messages().name),
                (InputField::MinimumAverage, app.messages().minimum_average),
                (InputField::CapFinalGrade, app.messages().cap_final_grade),
                (
                    InputField::WeightedEvals,
                    app.messages().weighted_evaluations,
                ),
            ] {
                app.input_field = field;
                let buffer = render(&app, 100, height);
                let text = (0..height)
                    .map(|y| row_text(&buffer, y))
                    .collect::<Vec<_>>()
                    .join("\n");
                assert!(text.contains(label), "missing {label} at {height}");
                assert!(text.contains("Esc"));
                assert!(text.contains("Enter"), "{height} {field:?}\n{text}");
                assert!(
                    buffer
                        .content
                        .iter()
                        .any(|cell| cell.fg == theme().input_active)
                );
            }
        }
    }
}

#[test]
fn edited_input_scrolls_horizontally_and_positions_a_real_cursor() {
    use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
    let mut app = App {
        screen: Screen::EditingCourse { is_new: true },
        edit_name: "界".repeat(70),
        ..Default::default()
    };
    app.edit_focused_text(KeyEvent::new(KeyCode::Left, KeyModifiers::NONE));
    let mut terminal = Terminal::new(TestBackend::new(60, 20)).unwrap();
    let completed = terminal
        .draw(|frame| draw(frame, &app, &Motion::default()))
        .unwrap();
    assert!(
        !completed
            .buffer
            .content
            .iter()
            .any(|cell| cell.symbol() == "|")
    );
    let cursor = terminal.get_cursor_position().unwrap();
    assert!(cursor.x < 60 && cursor.y < 20);
}

#[test]
fn search_and_json_editor_render_at_small_sizes_and_show_native_hints() {
    for language in [Language::English, Language::Spanish] {
        let mut app = App {
            language,
            ..Default::default()
        };
        app.start_search();
        for (width, height) in [(0, 0), (1, 1), (12, 5), (50, 16)] {
            render(&app, width, height);
        }
        let buffer = render(&app, 90, 24);
        let text = (0..24)
            .map(|y| row_text(&buffer, y))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains(app.messages().search_empty));
        assert!(text.contains("Esc"));
        app.cancel_search();
        app.start_ai_import();
        app.import_goto_paste();
        app.import_handle_paste("{broken}".into());
        for (width, height) in [(0, 0), (1, 1), (12, 5), (50, 16)] {
            render(&app, width, height);
        }
        let buffer = render(&app, 100, 30);
        let text = (0..30)
            .map(|y| row_text(&buffer, y))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(text.contains("{broken}"));
        assert!(text.contains("F2"));
        assert!(text.contains("F3"));
        assert!(text.contains("Esc"));
    }
}

fn screen_text(app: &App, width: u16, height: u16) -> String {
    let buffer = render(app, width, height);
    (0..height)
        .map(|y| row_text(&buffer, y))
        .collect::<Vec<_>>()
        .join("\n")
}

/// A course that needs 69 in the last of its two evaluations.
fn app_with_course(language: Language) -> App {
    let mut course = Course::new("Structural Mechanics".to_string(), 55.0);
    let mut category = Category::new("Exams".to_string(), 100.0);
    category.evaluations = vec![
        Evaluation::with_grade("Midterm".to_string(), 40.0),
        Evaluation::new("Final".to_string()),
    ];
    course.categories.push(category);
    let mut app = App {
        language,
        selected_course: Some(0),
        selected_category: Some(0),
        use_nerd_fonts: false,
        ..Default::default()
    };
    app.courses_mut().push(course);
    app
}

#[test]
fn the_grade_needed_is_big_and_whole_at_every_size() {
    let digits: Vec<String> = big_number::big_number(69)
        .iter()
        .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
        .collect();
    for language in [Language::English, Language::Spanish] {
        let app = app_with_course(language);
        for (width, height) in [(80, 24), (80, 50), (100, 24), (120, 30), (160, 50)] {
            let text = screen_text(&app, width, height);
            for row in &digits {
                assert!(text.contains(row.trim_end()), "{width}x{height}\n{text}");
            }
            for word in [app.messages().need, "Final", app.messages().metric_goal] {
                assert!(text.contains(word), "{width}x{height} {word}\n{text}");
            }
        }
    }
}

#[test]
fn only_a_short_terminal_gives_up_the_bar() {
    let app = app_with_course(Language::Spanish);
    assert!(!screen_text(&app, 120, 24).contains('\u{2592}'));
    assert!(screen_text(&app, 80, 40).contains('\u{2592}'));
    assert!(screen_text(&app, 120, 40).contains('\u{2592}'));
}

#[test]
fn eighty_columns_show_names_and_grades_in_every_panel() {
    let text = screen_text(&app_with_course(Language::Spanish), 80, 24);
    for expected in ["Structural", "Midterm", "Final", "40"] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

#[test]
fn the_main_screen_survives_any_size() {
    let mut app = app_with_course(Language::Spanish);
    for screen in [
        Screen::Main,
        Screen::EditingEvaluation { is_new: false },
        Screen::EnteringGlobalGrade,
        Screen::Help,
    ] {
        app.screen = screen;
        for width in [0, 1, 5, 20, 47, 80] {
            for height in [0, 1, 4, 9, 24] {
                render(&app, width, height);
            }
        }
    }
}

#[test]
fn help_scrolls_to_its_last_shortcut_on_a_short_terminal() {
    for language in [Language::English, Language::Spanish] {
        let mut app = App {
            screen: Screen::Help,
            language,
            ..Default::default()
        };
        let last = app.messages().change_language;
        assert!(!screen_text(&app, 80, 24).contains(&format!("L            {last}")));
        app.scroll_help(i32::MAX, help_max_scroll(&app, 80, 24));
        assert!(screen_text(&app, 80, 24).contains(&format!("L            {last}")));
        // Everything fits on a tall one, whatever offset was left behind.
        assert_eq!(help_max_scroll(&app, 80, 60), 0);
        assert!(screen_text(&app, 80, 60).contains(app.messages().help_group_global));
    }
}

#[test]
fn the_evaluation_form_fits_a_standard_terminal() {
    let mut app = app_with_course(Language::Spanish);
    app.focus = Focus::Evaluations;
    app.selected_evaluation = Some(1);
    app.start_edit_evaluation();
    let text = screen_text(&app, 80, 24);
    for expected in [
        app.messages().grade,
        app.messages().name,
        app.messages().need_to_pass,
        "Esc",
    ] {
        assert!(text.contains(expected), "{expected}\n{text}");
    }
}

#[test]
fn an_empty_semester_says_how_to_start_from_any_panel() {
    for language in [Language::English, Language::Spanish] {
        let mut app = App {
            language,
            use_nerd_fonts: false,
            ..Default::default()
        };
        for focus in [Focus::Courses, Focus::Categories, Focus::Evaluations] {
            app.focus = focus;
            for (width, height) in [(80, 24), (120, 60)] {
                let text = screen_text(&app, width, height);
                assert!(text.contains(app.messages().empty_courses), "{text}");
                assert!(
                    text.contains(&format!("[n] {}", app.messages().new)),
                    "{text}"
                );
            }
        }
    }
}

#[test]
fn an_empty_category_or_course_offers_the_key_that_fills_it() {
    let mut app = app_with_course(Language::Spanish);
    app.courses_mut()[0].categories[0].evaluations.clear();
    let text = screen_text(&app, 120, 34);
    assert!(text.contains(app.messages().no_evaluations), "{text}");
    assert!(
        text.contains(&format!("[n] {}", app.messages().new_eval)),
        "{text}"
    );

    app.courses_mut()[0].categories.clear();
    app.selected_category = None;
    let text = screen_text(&app, 120, 34);
    assert!(text.contains(app.messages().empty_categories), "{text}");
    assert!(text.contains(&format!("[c] {}", app.messages().new_category)));
}

#[test]
fn a_course_shows_every_category_with_its_evaluations_at_once() {
    let mut app = app_with_course(Language::English);
    let mut labs = Category::new("Labs".to_string(), 0.0);
    labs.evaluations = vec![
        Evaluation::with_grade("Lab one".to_string(), 81.0),
        Evaluation::with_grade("Lab two".to_string(), 72.5),
    ];
    app.courses_mut()[0].categories.push(labs);
    for (width, height) in [(80, 24), (120, 40)] {
        let text = screen_text(&app, width, height);
        for expected in ["Exams", "Midterm", "Final", "Labs", "Lab one", "81", "72.5"] {
            assert!(
                text.contains(expected),
                "{width}x{height} {expected}\n{text}"
            );
        }
    }
}

#[test]
fn a_long_course_scrolls_to_keep_the_cursor_in_view() {
    let mut app = app_with_course(Language::English);
    app.courses_mut()[0].categories[0].evaluations = (0..60)
        .map(|i| Evaluation::new(format!("Quiz {i}")))
        .collect();
    app.focus = Focus::Categories;
    app.goto_last();
    let text = screen_text(&app, 80, 24);
    assert!(text.contains("Quiz 59"), "{text}");
    assert!(!text.contains("Quiz 0 "), "{text}");
}

#[test]
fn home_lists_the_hardest_course_first_and_names_it() {
    for language in [Language::English, Language::Spanish] {
        let mut app = app_with_course(language);
        let mut easy = Course::new("Poetry".to_string(), 55.0);
        let mut category = Category::new("Essays".to_string(), 100.0);
        category.evaluations = vec![Evaluation::with_grade("One".to_string(), 90.0)];
        easy.categories.push(category);
        app.courses_mut().insert(0, easy);
        app.screen = Screen::Home;
        let m = app.messages();
        for (width, height) in [(80, 24), (130, 50)] {
            let text = screen_text(&app, width, height);
            let headline = format!("{} Structural Mechanics", m.home_start_with);
            assert!(text.contains(&headline), "{text}");
            let hard = text.rfind("Structural Mechanics").unwrap();
            assert!(hard < text.find("Poetry").unwrap(), "{text}");
            assert!(
                text.contains(&format!("69 {} Final", m.metric_in)),
                "{text}"
            );
            assert!(text.contains(m.word_secured), "{text}");
        }
    }
}

#[test]
fn home_survives_any_size() {
    let mut app = app_with_course(Language::Spanish);
    app.semesters.push(app.semesters[0].clone());
    app.screen = Screen::Home;
    for width in [0, 1, 10, 25, 40, 80, 200] {
        for height in [0, 1, 4, 8, 24, 70] {
            render(&app, width, height);
        }
    }
}

#[test]
fn the_wordmark_fills_a_tall_dashboard_and_yields_on_a_short_one() {
    let mut app = app_with_course(Language::English);
    app.screen = Screen::Home;
    let last_row = r"\|__| \|__|\|__|\|__|\|_______|\|__| \|__|";
    assert!(screen_text(&app, 120, 50).contains(last_row));
    let short = screen_text(&app, 80, 18);
    assert!(!short.contains(last_row));
    assert!(short.contains("Structural Mechanics"));
}

#[test]
fn categories_are_boxed_only_while_the_whole_course_fits() {
    let mut app = app_with_course(Language::English);
    let boxed = screen_text(&app, 120, 34);
    assert!(
        boxed.contains("\u{256d}\u{2500} Exams 100% \u{2500}"),
        "{boxed}"
    );

    app.courses_mut()[0].categories[0].evaluations = (0..40)
        .map(|i| Evaluation::new(format!("Quiz {i}")))
        .collect();
    let long = screen_text(&app, 120, 34);
    assert!(!long.contains("\u{256d}\u{2500} Exams"), "{long}");
    assert!(long.contains("Exams 100% \u{2500}"), "{long}");
}

#[test]
fn a_semester_average_reads_the_same_everywhere_on_home() {
    // 76.5 rounds up like any grade; formatting alone would round it to even.
    let mut app = app_with_course(Language::English);
    let mut category = Category::new("Exams".to_string(), 100.0);
    category.evaluations = vec![
        Evaluation::with_grade("One".to_string(), 74.0),
        Evaluation::with_grade("Two".to_string(), 79.0),
    ];
    app.courses_mut()[0].categories = vec![category];
    app.semesters.push(app.semesters[0].clone());
    app.screen = Screen::Home;
    let text = screen_text(&app, 120, 50);
    assert!(text.contains("77"), "{text}");
    assert!(!text.contains("76 "), "{text}");
}

#[test]
fn the_grade_form_says_what_the_typed_grade_would_leave_to_do() {
    let mut app = app_with_course(Language::English);
    app.courses_mut()[0].categories[0]
        .evaluations
        .push(Evaluation::new("Retake".to_string()));
    app.selected_evaluation = Some(1);
    app.focus = Focus::Evaluations;
    app.start_edit_evaluation();
    // 40 graded out of three: (163.5 - 40) / 2 on each of the other two.
    let ask = |app: &App| screen_text(app, 80, 24);
    assert!(
        ask(&app).contains("Need 62 in each pending one"),
        "{}",
        ask(&app)
    );
    app.edit_grade = "80".into();
    assert!(
        ask(&app).contains("With 80: need 44 in Retake"),
        "{}",
        ask(&app)
    );
    app.edit_grade = "5".into();
    assert!(ask(&app).contains("With 5: cannot pass"), "{}", ask(&app));
    app.edit_grade = "8.0.".into();
    assert!(
        ask(&app).contains(app.messages().percent_invalid),
        "{}",
        ask(&app)
    );
}

#[test]
fn a_category_with_a_minimum_is_asked_for_apart_from_the_rest() {
    let mut app = app_with_course(Language::English);
    let mut quizzes = Category::new("Quizzes".to_string(), 40.0);
    quizzes.evaluations = vec![
        Evaluation::with_grade("Q1".to_string(), 40.0),
        Evaluation::new("Q2".to_string()),
        Evaluation::new("Q3".to_string()),
    ];
    quizzes.rules.minimum_average = Some(60.0);
    quizzes.rules.on_minimum_not_met = crate::model::MinimumNotMetAction::FailCourse;
    let course = &mut app.courses_mut()[0];
    course.categories[0].weight = 60.0;
    course.categories.push(quizzes);
    let text = screen_text(&app, 120, 40);
    assert!(text.contains("Need in Quizzes"), "{text}");
    assert!(text.contains(app.messages().in_the_rest), "{text}");
}
