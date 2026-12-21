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

//! Event handling for keyboard input.
//!
//! This module handles all keyboard events and dispatches them
//! to the appropriate handlers based on the current screen.

use crate::app::{App, Focus, Screen};
use crossterm::event::{
    self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind,
};
use std::time::Duration;

/// Wait for the next event and handle it, for `timeout` at most when there is
/// one. Returns whether an event arrived.
pub fn handle_events(app: &mut App, timeout: Option<Duration>) -> color_eyre::Result<bool> {
    if let Some(timeout) = timeout
        && !event::poll(timeout)?
    {
        return Ok(false);
    }

    match event::read()? {
        // The import screens consume whole paste events (they parse
        // multi-line JSON).  Everywhere else the first line goes into the
        // focused form field, as if typed.
        Event::Paste(s) => match app.screen {
            Screen::Searching => app.search_paste(&s),
            Screen::ImportPaste => app.import_handle_paste(s),
            Screen::ImportBackup => app.import_backup_paste(s),
            _ => app.paste_into_focused_field(&s),
        },
        // Only handle key press events, not release
        Event::Key(key) if key.kind == KeyEventKind::Press => handle_key_event(app, key)?,
        Event::Mouse(mouse) => handle_mouse_event(app, &mouse)?,
        _ => {}
    }
    Ok(true)
}

/// Handle a mouse event.
///
/// Only the wheel is consumed, and only when the mouse-scroll setting is on:
/// enabling capture stops the terminal's own text selection, so the feature
/// is opt-in. The wheel maps to Up/Down key events fed through the regular
/// dispatch, so every screen navigates exactly as it does with the keyboard
/// — there is no per-screen mouse code to keep in sync.
fn handle_mouse_event(app: &mut App, mouse: &MouseEvent) -> color_eyre::Result<()> {
    if !app.mouse_scroll {
        return Ok(());
    }
    let code = match mouse.kind {
        MouseEventKind::ScrollUp => KeyCode::Up,
        MouseEventKind::ScrollDown => KeyCode::Down,
        _ => return Ok(()),
    };
    handle_key_event(app, KeyEvent::new(code, KeyModifiers::NONE))
}

/// Dispatch a key-press event to the correct handler based on the current
/// screen.
fn handle_key_event(app: &mut App, key: crossterm::event::KeyEvent) -> color_eyre::Result<()> {
    {
        if key.code == KeyCode::Char('/')
            && !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            && matches!(
                app.screen,
                Screen::Main | Screen::Home | Screen::SelectingTemplate
            )
        {
            app.start_search();
            return Ok(());
        }
        // Global: Ctrl+Z / Ctrl+Y for undo / redo (Main screen only — popups
        // and forms have their own Esc-based cancel semantics).
        if app.screen == Screen::Main && key.modifiers.contains(KeyModifiers::CONTROL) {
            match key.code {
                KeyCode::Char('z') => {
                    app.undo();
                    return Ok(());
                }
                KeyCode::Char('y') => {
                    app.redo();
                    return Ok(());
                }
                _ => {}
            }
        }

        // Global: Shift+L for language selection (works from main screen)
        if key.code == KeyCode::Char('L')
            && key.modifiers.contains(KeyModifiers::SHIFT)
            && matches!(app.screen, Screen::Main | Screen::Home)
        {
            app.show_language_popup();
            return Ok(());
        }

        // Global: Shift+S for settings (works from main screen and Home)
        if key.code == KeyCode::Char('S')
            && key.modifiers.contains(KeyModifiers::SHIFT)
            && matches!(app.screen, Screen::Main | Screen::Home)
        {
            app.show_settings();
            return Ok(());
        }

        // Ctrl+R toggles advanced rules in category edit popup
        if key.code == KeyCode::Char('r')
            && key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(app.screen, Screen::EditingCategory { .. })
        {
            app.toggle_advanced_rules();
            return Ok(());
        }

        if key
            .modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
            && app.is_text_entry()
        {
            app.edit_focused_text(key);
            return Ok(());
        }

        // ? toggles field help panel in category/course edit popup
        if key.code == KeyCode::Char('?')
            && matches!(
                app.screen,
                Screen::EditingCategory { .. } | Screen::EditingCourse { .. }
            )
        {
            app.toggle_field_help();
            return Ok(());
        }

        // ? from the main screen opens the global help overlay; pressing it
        // again (or Esc) closes it.
        if key.code == KeyCode::Char('?') {
            if matches!(app.screen, Screen::Main | Screen::Home) {
                app.show_help();
                return Ok(());
            } else if app.screen == Screen::Help {
                app.close_help();
                return Ok(());
            }
        }

        match &app.screen {
            Screen::Main => handle_main_keys(app, key.code, key.modifiers),
            Screen::Home => handle_home_keys(app, key.code),
            Screen::Welcome => handle_welcome_keys(app, key.code),
            Screen::WelcomeFonts => handle_welcome_fonts_keys(app, key.code),
            Screen::EditingSemester { .. } => handle_edit_semester_keys(app, key.code),
            Screen::EditingAttendance => handle_attendance_keys(app, key.code),
            Screen::ConfirmDeleteSemester => handle_confirm_delete_semester_keys(app, key.code),
            Screen::SelectingTemplate => handle_template_keys(app, key.code),
            Screen::EditingCourse { .. } => handle_edit_course_keys(app, key.code),
            Screen::EditingCategory { .. } => handle_edit_category_keys(app, key.code),
            Screen::EditingEvaluation { .. } => handle_edit_evaluation_keys(app, key.code),
            Screen::ConfirmDelete => handle_delete_keys(app, key.code),
            Screen::ConfirmDeleteTemplate => handle_delete_template_keys(app, key.code),
            Screen::SavingTemplate => handle_save_template_keys(app, key.code),
            Screen::SelectingLanguage => handle_language_keys(app, key.code),
            Screen::Settings => handle_settings_keys(app, key.code),
            Screen::BulkAddEvaluations => handle_bulk_add_keys(app, key.code),
            Screen::EnteringGlobalGrade => handle_global_grade_keys(app, key.code),
            Screen::Help => handle_help_keys(app, key.code)?,
            Screen::ImportPrompt => handle_import_prompt_keys(app, key.code),
            Screen::ImportPaste => handle_import_paste_keys(app, key),
            Screen::ImportPreview => handle_import_preview_keys(app, key.code)?,
            Screen::ImportBackup => handle_import_backup_keys(app, key.code),
            Screen::Searching => handle_search_keys(app, key),
        }
    }
    Ok(())
}

fn handle_search_keys(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.cancel_search(),
        KeyCode::Enter => app.confirm_search(),
        KeyCode::Up => app.search_move(-1),
        KeyCode::Down => app.search_move(1),
        KeyCode::PageUp => app.search_move(-10),
        KeyCode::PageDown => app.search_move(10),
        _ => app.search_edit(key),
    }
}

/// Shared form input handler (Esc, Tab, Enter, Backspace, Char).
/// Shared key handling for every form popup.
///
/// Toggle fields are handled here too: a form that routed them to the text
/// path used to type into whatever buffer happened to be returned.
fn handle_form_keys(app: &mut App, key: KeyCode, confirm: fn(&mut App), cancel: fn(&mut App)) {
    if app.input_field.is_toggle() {
        match key {
            KeyCode::Esc => cancel(app),
            KeyCode::Tab | KeyCode::Down => app.next_input_field(),
            KeyCode::BackTab | KeyCode::Up => app.previous_input_field(),
            // Enter cycles the toggle, as the field help and the cycle
            // function's own doc promise; confirm from any text field
            // (every form's Tab cycle reaches one).
            KeyCode::Enter => app.cycle_toggle_field(),
            KeyCode::Char(' ') | KeyCode::Right | KeyCode::Char('l') => app.cycle_toggle_field(),
            KeyCode::Left | KeyCode::Char('h') => app.cycle_toggle_field_reverse(),
            _ => {}
        }
        return;
    }

    match key {
        KeyCode::Esc => cancel(app),
        KeyCode::Tab | KeyCode::Down => app.next_input_field(),
        KeyCode::BackTab | KeyCode::Up => app.previous_input_field(),
        KeyCode::Enter => confirm(app),
        _ => app.edit_focused_text(KeyEvent::new(key, KeyModifiers::NONE)),
    }
}

/// Handle keys in the main screen.
fn handle_main_keys(app: &mut App, key: KeyCode, modifiers: KeyModifiers) {
    // Clear any status message on the next user action
    app.clear_status();

    // Ctrl+N: bulk-add evaluations (only when focused on evaluations or categories)
    if key == KeyCode::Char('n') && modifiers.contains(KeyModifiers::CONTROL) {
        if matches!(app.focus, Focus::Evaluations | Focus::Categories)
            && !app.is_on_virtual_global()
        {
            app.start_bulk_add_evaluations();
        }
        return;
    }

    match key {
        // Quit
        KeyCode::Char('q') => app.should_quit = true,

        // Focus navigation
        KeyCode::Tab => app.cycle_focus(),
        KeyCode::Left | KeyCode::Char('h') => {
            if app.focus == Focus::Courses {
                app.show_home();
            } else {
                app.focus_left();
            }
        }
        KeyCode::Right | KeyCode::Char('l') => app.focus_right(),

        // Item navigation (up/down within current focus)
        KeyCode::Up | KeyCode::Char('k') => match app.focus {
            Focus::Courses => app.previous_course(),
            Focus::Categories => app.previous_category(),
            Focus::Evaluations => app.previous_evaluation(),
        },
        KeyCode::Down | KeyCode::Char('j') => match app.focus {
            Focus::Courses => app.next_course(),
            Focus::Categories => app.next_category(),
            Focus::Evaluations => app.next_evaluation(),
        },

        // Jump to first / last item in current focus
        KeyCode::Home => app.goto_first(),
        KeyCode::End | KeyCode::Char('G') => app.goto_last(),

        // Attendance belongs to the course, so it opens from the courses panel.
        KeyCode::Char('a') if matches!(app.focus, Focus::Courses | Focus::Categories) => {
            app.start_edit_attendance()
        }

        // Create new item. Without courses nothing else can be created, so the
        // focus does not matter.
        KeyCode::Char('n') if app.courses().is_empty() => app.start_new_course(),
        KeyCode::Char('n') => match app.focus {
            Focus::Courses => app.start_new_course(),
            Focus::Categories => {
                if app.is_on_virtual_global() {
                    app.start_global_grade_entry();
                } else {
                    app.start_new_category();
                }
            }
            Focus::Evaluations => {
                if app.is_on_virtual_global() {
                    app.start_global_grade_entry();
                } else {
                    app.start_new_evaluation();
                }
            }
        },

        // Edit selected item
        KeyCode::Enter => match app.focus {
            Focus::Courses => app.start_edit_course(),
            Focus::Categories => {
                if app.is_on_virtual_global() {
                    app.start_global_grade_entry();
                } else {
                    app.start_edit_category();
                }
            }
            Focus::Evaluations => {
                if app.is_on_virtual_global() {
                    app.start_global_grade_entry();
                } else {
                    app.start_edit_evaluation();
                }
            }
        },

        // Typing a grade over an evaluation starts entering it
        KeyCode::Char(digit) if digit.is_ascii_digit() && app.focus == Focus::Evaluations => {
            app.start_quick_grade(digit);
        }

        // Delete selected item (no-op on virtual global category)
        KeyCode::Char('d') if !app.is_on_virtual_global() => {
            app.request_delete();
        }

        // Auto-balance weights for current course
        KeyCode::Char('b') if app.current_course().is_some() => {
            app.auto_balance_weights();
        }

        // Save current course as template
        KeyCode::Char('t') if app.current_course().is_some() => {
            app.start_save_as_template();
        }

        // Enter global exam grade
        KeyCode::Char('g') if app.focus == Focus::Courses && app.current_course().is_some() => {
            app.start_global_grade_entry();
        }

        // Yank (copy) the current evaluation
        KeyCode::Char('y') if app.focus == Focus::Evaluations && !app.is_on_virtual_global() => {
            app.yank_evaluation();
        }

        // Share the course's structure, without grades
        KeyCode::Char('e') if app.focus == Focus::Courses && app.current_course().is_some() => {
            app.share_course();
        }

        // "What if" mode: edit freely, nothing is saved until it ends
        KeyCode::Char('s') => app.toggle_simulation(),

        // Paste the yanked evaluation into the current category
        KeyCode::Char('p') if app.focus == Focus::Evaluations && !app.is_on_virtual_global() => {
            app.paste_evaluation();
        }

        _ => {}
    }
}

/// Handle keys in the template selection screen.
fn handle_template_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.cancel_edit(),
        KeyCode::Up | KeyCode::Char('k') => app.previous_template(),
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => app.next_template(),
        KeyCode::Enter => app.confirm_template_selection(),
        KeyCode::Char('d') => app.request_delete_template(),
        _ => {}
    }
}

/// Handle keys in the delete template confirmation screen.
fn handle_delete_template_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter | KeyCode::Char('y') => app.delete_current_template(),
        KeyCode::Esc | KeyCode::Char('n') => {
            app.screen = Screen::SelectingTemplate;
        }
        _ => {}
    }
}

/// Handle keys in the course editing screen.
/// Toggle fields (GlobalPolicy) cycle on Space/Left/Right; Enter always confirms.
fn handle_edit_course_keys(app: &mut App, key: KeyCode) {
    handle_form_keys(app, key, App::confirm_course, App::cancel_edit);
}

/// Handle keys in the category editing screen.
/// Toggle fields (AvgMethod, OnMinNotMet, RoundBeforeWeight) cycle on Space/Left/Right;
/// Enter always confirms.
fn handle_edit_category_keys(app: &mut App, key: KeyCode) {
    handle_form_keys(app, key, App::confirm_category, App::cancel_edit);
}

/// Handle keys in the evaluation editing screen.
fn handle_edit_evaluation_keys(app: &mut App, key: KeyCode) {
    handle_form_keys(app, key, App::confirm_evaluation, App::cancel_edit);
}

/// Handle keys in the delete confirmation screen.
fn handle_delete_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter | KeyCode::Char('y') => app.delete_current(),
        KeyCode::Esc | KeyCode::Char('n') => app.cancel_edit(),
        _ => {}
    }
}

/// Handle keys in the language selection screen.
fn handle_language_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.cancel_language_selection(),
        KeyCode::Up | KeyCode::Char('k') => app.previous_language(),
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => app.next_language(),
        KeyCode::Enter => app.confirm_language_selection(),
        _ => {}
    }
}

/// Handle keys in the save template screen.
fn handle_save_template_keys(app: &mut App, key: KeyCode) {
    handle_form_keys(app, key, App::confirm_save_template, App::cancel_edit);
}

/// Handle keys in the settings screen.
fn handle_settings_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.cancel_settings(),
        KeyCode::Enter => app.confirm_settings(),
        KeyCode::Up | KeyCode::Char('k') => app.previous_setting(),
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => app.next_setting(),
        KeyCode::Char(' ') | KeyCode::Right | KeyCode::Char('l') => app.toggle_current_setting(),
        KeyCode::Left | KeyCode::Char('h') => app.toggle_current_setting_reverse(),
        _ => {}
    }
}

/// Handle keys in the bulk-add evaluations popup.
/// Two fields: Name (base name) and Count (number of evaluations).
fn handle_bulk_add_keys(app: &mut App, key: KeyCode) {
    use crate::app::InputField;
    let on_name = app.input_field == InputField::Name;

    match key {
        KeyCode::Esc => app.cancel_bulk_add(),
        KeyCode::Enter => app.confirm_bulk_add(),
        KeyCode::Tab | KeyCode::BackTab => {
            app.input_field = if on_name {
                InputField::Grade // reuse Grade as the "count" field
            } else {
                InputField::Name
            };
        }
        _ => app.edit_focused_text(KeyEvent::new(key, KeyModifiers::NONE)),
    }
}

/// Handle keys in the global help overlay.
/// Any of Esc / q / Enter closes the overlay — pressing `?` again is handled
/// by the global toggle above.
fn handle_help_keys(app: &mut App, key: KeyCode) -> color_eyre::Result<()> {
    let delta = match key {
        KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter => {
            app.close_help();
            return Ok(());
        }
        KeyCode::Down | KeyCode::Char('j') => 1,
        KeyCode::Up | KeyCode::Char('k') => -1,
        KeyCode::PageDown | KeyCode::Char(' ') => 10,
        KeyCode::PageUp => -10,
        KeyCode::Home => i32::MIN,
        KeyCode::End | KeyCode::Char('G') => i32::MAX,
        _ => return Ok(()),
    };
    let (width, height) = crossterm::terminal::size()?;
    app.scroll_help(delta, crate::ui::help_max_scroll(app, width, height));
    Ok(())
}

/// Handle keys in the global grade entry popup.
fn handle_global_grade_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.cancel_global_grade(),
        KeyCode::Enter => app.confirm_global_grade(),
        _ => app.edit_focused_text(KeyEvent::new(key, KeyModifiers::NONE)),
    }
}

/// Step 1 of the AI import wizard — copy the prompt to the clipboard, scroll
/// it, enter the full-screen view, or advance to the paste step.
fn handle_import_prompt_keys(app: &mut App, key: KeyCode) {
    // In full-screen mode the scrolling and exit shortcuts are the only
    // active keys so the terminal's selection isn't interrupted.
    if app.import_prompt_fullscreen {
        match key {
            KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('f') | KeyCode::Char('F') => {
                app.import_toggle_fullscreen()
            }
            KeyCode::Down | KeyCode::Char('j') => app.import_scroll_prompt(1),
            KeyCode::Up | KeyCode::Char('k') => app.import_scroll_prompt(-1),
            KeyCode::PageDown | KeyCode::Char(' ') => app.import_scroll_prompt(10),
            KeyCode::PageUp => app.import_scroll_prompt(-10),
            KeyCode::Home | KeyCode::Char('g') => app.import_scroll_prompt_top(),
            KeyCode::End | KeyCode::Char('G') => app.import_scroll_prompt_bottom(),
            _ => {}
        }
        return;
    }

    match key {
        KeyCode::Esc => app.import_cancel(),
        KeyCode::Char('c') | KeyCode::Char('y') => app.import_copy_prompt(),
        KeyCode::Char('f') | KeyCode::Char('F') => app.import_toggle_fullscreen(),
        KeyCode::Down | KeyCode::Char('j') => app.import_scroll_prompt(1),
        KeyCode::Up | KeyCode::Char('k') => app.import_scroll_prompt(-1),
        KeyCode::PageDown => app.import_scroll_prompt(10),
        KeyCode::PageUp => app.import_scroll_prompt(-10),
        KeyCode::Home => app.import_scroll_prompt_top(),
        KeyCode::End => app.import_scroll_prompt_bottom(),
        KeyCode::Enter => app.import_goto_paste(),
        _ => {}
    }
}

/// Step 2 of the AI import wizard — waits for a paste event.  Pure key events
/// only support going back or cancelling; the actual paste content is fed in
/// via [`App::import_handle_paste`] from the [`Event::Paste`] branch.
fn handle_import_paste_keys(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Esc => app.import_cancel(),
        KeyCode::F(2) => app.import_validate_editor(),
        KeyCode::F(3) => app.import_back_to_prompt(),
        _ => app.import_edit_json(key),
    }
}

/// Step 3 of the AI import wizard — preview and confirm/back/cancel.
fn handle_import_preview_keys(app: &mut App, key: KeyCode) -> color_eyre::Result<()> {
    match key {
        KeyCode::Esc => app.import_cancel(),
        KeyCode::Char('b') => app.import_back_to_paste(),
        KeyCode::Char('t') => app.import_preview_save_template(),
        KeyCode::Enter => app.import_confirm(),
        KeyCode::Down | KeyCode::Char('j') => scroll_import_preview(app, 1)?,
        KeyCode::Up | KeyCode::Char('k') => scroll_import_preview(app, -1)?,
        KeyCode::PageDown => scroll_import_preview(app, 10)?,
        KeyCode::PageUp => scroll_import_preview(app, -10)?,
        _ => {}
    }
    Ok(())
}

fn scroll_import_preview(app: &mut App, delta: i32) -> color_eyre::Result<()> {
    let (width, height) = crossterm::terminal::size()?;
    let max_scroll = crate::ui::import_preview_max_scroll(app, width, height);
    app.import_scroll_preview(delta, max_scroll);
    Ok(())
}

/// Home screen: semester list plus the dashboard.
fn handle_home_keys(app: &mut App, key: KeyCode) {
    app.clear_status();

    match key {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Esc => app.close_home(),

        KeyCode::Up | KeyCode::Char('k') => app.previous_semester(),
        KeyCode::Down | KeyCode::Char('j') => app.next_semester(),

        KeyCode::Enter | KeyCode::Right | KeyCode::Char('l') => app.enter_semester(),

        KeyCode::Char('n') => app.start_new_semester(),
        KeyCode::Char('r') => app.start_rename_semester(),
        KeyCode::Char('d') => app.start_delete_semester(),

        KeyCode::Char('K') => app.move_semester_up(),
        KeyCode::Char('J') => app.move_semester_down(),

        KeyCode::Char('e') => app.export_backup(),
        KeyCode::Char('i') => app.start_import_backup(),

        _ => {}
    }
}

/// Backup import: a path field, then a confirmation of what it holds.
fn handle_import_backup_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.cancel_import_backup(),
        KeyCode::Enter => app.confirm_import_backup(),
        _ => app.edit_focused_text(KeyEvent::new(key, KeyModifiers::NONE)),
    }
}

/// Single-field form for creating or renaming a semester.
fn handle_edit_semester_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.show_home(),
        KeyCode::Enter => app.confirm_semester(),
        _ => app.edit_focused_text(KeyEvent::new(key, KeyModifiers::NONE)),
    }
}

fn handle_confirm_delete_semester_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Enter | KeyCode::Char('y') => app.confirm_delete_semester(),
        KeyCode::Esc | KeyCode::Char('n') => app.show_home(),
        _ => {}
    }
}

/// First run, step 1: language. Deliberately has no quit key — the wizard is
/// two answers long and both are needed before anything else makes sense.
fn handle_welcome_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Down | KeyCode::Char('j') => app.welcome_next_language(),
        KeyCode::Up | KeyCode::Char('k') => app.welcome_previous_language(),
        KeyCode::Enter => app.welcome_confirm_language(),
        _ => {}
    }
}

/// First run, step 2: Nerd Font icons.
fn handle_welcome_fonts_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Left | KeyCode::Char('h') => app.welcome_set_fonts(true),
        KeyCode::Right | KeyCode::Char('l') => app.welcome_set_fonts(false),
        KeyCode::Char(' ') | KeyCode::Tab => app.welcome_toggle_fonts(),
        KeyCode::Enter => app.welcome_finish(),
        KeyCode::Esc => app.welcome_back(),
        _ => {}
    }
}

/// Attendance popup: three numbers and one toggle.
fn handle_attendance_keys(app: &mut App, key: KeyCode) {
    handle_form_keys(app, key, App::confirm_attendance, App::cancel_edit);
}

#[cfg(test)]
#[path = "events_tests.rs"]
mod tests;
