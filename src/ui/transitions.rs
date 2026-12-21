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

//! Rendering-only motion, independent from saved application data.
//!
//! Each frame compares the state with the one drawn before, and what changed
//! decides what moves. Any key ends whatever is still running, so motion never
//! stands between the user and the app. At rest nothing moves but the light on
//! the wordmark, which sleeps between one pass and the next.

use std::time::{Duration, Instant};

use ratatui::{Frame, buffer::Buffer, layout::Rect, style::Color};
use tachyonfx::{CellFilter, ColorSpace, Effect, Interpolation, fx, pattern::SweepPattern};
use uuid::Uuid;

use super::home::dashboard_panel;
use super::theme::theme;
use super::wheel::distance;
use super::{course_panel, summary_area};
use crate::app::{App, Screen, StatusSeverity};
use crate::model::{Course, PathToPass};

const FRAME: Duration = Duration::from_millis(16);
/// How long the grade takes to travel to its new value.
const GRADE_TRAVEL: Duration = Duration::from_millis(300);
/// How long the points gained or lost stay on screen.
const GAIN_SHOWN: Duration = Duration::from_millis(1800);

/// How long the light takes to cross the wordmark, and how often it does.
const SHINE: Duration = Duration::from_millis(1400);
const SHINE_EVERY: Duration = Duration::from_secs(7);
/// Frames of the light: slow enough not to need all of [`FRAME`]'s.
const SHINE_FRAME: Duration = Duration::from_millis(33);

/// How long a side list takes to turn to a new selection.
const TURN: Duration = Duration::from_millis(220);
/// A jump further than this is shown as if it came from here: spinning
/// through a long list would take the eye nowhere.
const TURN_MAX: isize = 3;
/// A secured course is worth two hops: up, down, up, down.
const HOP_STEP: Duration = Duration::from_millis(170);
const HOP_STEPS: u32 = 4;

/// Values that differ from the application state while something moves.
#[derive(Debug, Default, Clone, Copy)]
pub struct Motion {
    /// Grade to draw instead of the real one, on its way there.
    pub grade: Option<f64>,
    /// Points the last change was worth.
    pub gain: Option<f64>,
    /// The owl is in the air.
    pub hopping: bool,
    /// Items the side list still has to turn to its selection.
    pub turn: f64,
    /// How far the light has crossed the wordmark, from 0 to 1.
    pub shine: Option<f64>,
}

/// What just happened, and so what to animate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cue {
    Welcome,
    /// A whole screen took over: Home, or the semester opened from it.
    ScreenOpened,
    SemesterSwitched,
    Popup,
    CourseSwitched,
    CourseSecured,
    SimulationToggled,
    InputRejected,
}

/// The selected course as last drawn.
#[derive(Debug, Clone, Copy)]
struct SeenCourse {
    id: Uuid,
    grade: Option<f64>,
    secured: bool,
}

impl SeenCourse {
    fn new(course: &Course) -> Self {
        Self {
            id: course.id,
            grade: course.final_grade(),
            secured: course.path_to_pass() == PathToPass::Secured,
        }
    }
}

/// Progress through `duration`, from 0 to 1, slowing down as it ends.
fn ease_out(elapsed: Duration, duration: Duration) -> f64 {
    let progress = (elapsed.as_secs_f64() / duration.as_secs_f64()).min(1.0);
    1.0 - (1.0 - progress).powi(2)
}

/// A grade on its way from one value to another.
#[derive(Debug, Clone, Copy)]
struct GradeChange {
    from: f64,
    to: f64,
    elapsed: Duration,
}

impl GradeChange {
    fn motion(&self) -> Motion {
        let eased = ease_out(self.elapsed, GRADE_TRAVEL);
        Motion {
            grade: Some(self.from + (self.to - self.from) * eased),
            gain: Some(self.to - self.from),
            ..Motion::default()
        }
    }
}

/// The side list on screen, as last drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SeenList {
    /// The semester whose courses it lists; `None` for the semesters.
    semester: Option<Uuid>,
    selected: usize,
    len: usize,
}

impl SeenList {
    fn new(app: &App) -> Option<Self> {
        match app.screen {
            Screen::Home => Some(Self {
                semester: None,
                selected: app.selected_semester,
                len: app.semesters.len(),
            }),
            Screen::Main => Some(Self {
                semester: Some(app.current_semester().id),
                selected: app.selected_course?,
                len: app.courses().len(),
            }),
            _ => None,
        }
    }

    /// Items between this selection and the one in `next`, when both are the
    /// same list.
    fn turn_to(&self, next: &Self) -> isize {
        if self.semester != next.semester || self.len != next.len {
            return 0;
        }
        distance(self.selected, next.selected, self.len).clamp(-TURN_MAX, TURN_MAX)
    }
}

#[derive(Default)]
pub struct Transitions {
    screen: Option<Screen>,
    semester: Option<Uuid>,
    course: Option<SeenCourse>,
    simulating: bool,
    status_since: Option<Instant>,
    last_frame: Option<Instant>,
    /// Time since the previous frame, for the effects already running.
    elapsed: Duration,
    /// Last frame as drawn, before any effect, to find what a popup covers.
    last_buffer: Option<Buffer>,
    cues: Vec<Cue>,
    effects: Vec<(Effect, Rect)>,
    grade: Option<GradeChange>,
    list: Option<SeenList>,
    /// Items the side list set off to turn, and for how long it has.
    turn: Option<(isize, Duration)>,
    /// Time since the owl started hopping.
    hop: Option<Duration>,
    /// Time since the light last set off, while the wordmark is on screen.
    shine: Option<Duration>,
}

impl Transitions {
    /// Notice what changed since the last frame. Call before drawing: the
    /// result goes into [`super::draw`].
    pub fn begin_frame(&mut self, app: &App) -> Motion {
        let now = Instant::now();
        let elapsed = self
            .last_frame
            .replace(now)
            .map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
        self.advance(app, elapsed)
    }

    fn advance(&mut self, app: &App, elapsed: Duration) -> Motion {
        self.elapsed = elapsed;
        if let Some(change) = &mut self.grade {
            change.elapsed += elapsed;
        }
        if self.grade.is_some_and(|c| c.elapsed >= GAIN_SHOWN) {
            self.grade = None;
        }

        self.shine = matches!(
            app.screen,
            Screen::Home | Screen::Welcome | Screen::WelcomeFonts
        )
        .then(|| {
            self.shine
                .map(|since| since + elapsed)
                .filter(|since| *since < SHINE_EVERY)
                .unwrap_or_default()
        });

        self.hop = self
            .hop
            .map(|since| since + elapsed)
            .filter(|since| *since < HOP_STEP * HOP_STEPS);

        self.turn = self
            .turn
            .map(|(items, since)| (items, since + elapsed))
            .filter(|(_, since)| *since < TURN);
        let list = SeenList::new(app);
        if let (Some(before), Some(now)) = (self.list, list)
            && before.turn_to(&now) != 0
        {
            self.turn = Some((before.turn_to(&now), Duration::ZERO));
        }
        self.list = list;

        self.notice(app);
        // The effects blend RGB colours, which the 256-colour palette lacks.
        if !app.animations || matches!(theme().text_primary, Color::Indexed(_)) {
            self.finish();
            self.shine = None;
        }
        Motion {
            turn: self.turn.map_or(0.0, |(items, since)| {
                items as f64 * (1.0 - ease_out(since, TURN))
            }),
            hopping: self
                .hop
                .is_some_and(|since| (since.as_millis() / HOP_STEP.as_millis()).is_multiple_of(2)),
            shine: self
                .shine
                .filter(|elapsed| *elapsed < SHINE)
                .map(|elapsed| elapsed.as_secs_f64() / SHINE.as_secs_f64()),
            ..self.grade.map(|c| c.motion()).unwrap_or_default()
        }
    }

    /// Compare with what was last seen and queue a cue for each difference.
    fn notice(&mut self, app: &App) {
        self.cues.clear();
        let previous = self.screen.replace(app.screen.clone());
        let screen_changed = previous.as_ref() != Some(&app.screen);
        if screen_changed {
            match app.screen {
                Screen::Welcome if previous.is_none() => self.cues.push(Cue::Welcome),
                Screen::Home if matches!(previous, None | Some(Screen::Main)) => {
                    self.cues.push(Cue::ScreenOpened);
                }
                Screen::Main if previous == Some(Screen::Home) => {
                    self.cues.push(Cue::ScreenOpened);
                }
                Screen::Main | Screen::Home | Screen::Welcome | Screen::WelcomeFonts => {}
                _ if previous.is_some() => self.cues.push(Cue::Popup),
                _ => {}
            }
        }

        let semester = Some(app.current_semester().id);
        if std::mem::replace(&mut self.semester, semester) != semester
            && !screen_changed
            && app.screen == Screen::Home
        {
            self.cues.push(Cue::SemesterSwitched);
        }

        let course = app.current_course().map(SeenCourse::new);
        let seen = std::mem::replace(&mut self.course, course);
        if app.screen == Screen::Main
            && let (Some(seen), Some(course)) = (seen, course)
        {
            if seen.id != course.id {
                self.grade = None;
                if !screen_changed {
                    self.cues.push(Cue::CourseSwitched);
                }
            } else {
                self.notice_grade(seen, course);
            }
        }

        if std::mem::replace(&mut self.simulating, app.is_simulating()) != app.is_simulating() {
            self.cues.push(Cue::SimulationToggled);
        }

        let status_changed =
            std::mem::replace(&mut self.status_since, app.status_since) != app.status_since;
        if status_changed
            && !screen_changed
            && app.is_text_entry()
            && app.status_severity == StatusSeverity::Warning
        {
            self.cues.push(Cue::InputRejected);
        }
    }

    fn notice_grade(&mut self, seen: SeenCourse, course: SeenCourse) {
        if let (Some(from), Some(to)) = (seen.grade, course.grade)
            && (to - from).abs() >= 0.05
        {
            self.grade = Some(GradeChange {
                from,
                to,
                elapsed: Duration::ZERO,
            });
        }
        if course.secured && !seen.secured {
            self.cues.push(Cue::CourseSecured);
            self.hop = Some(Duration::ZERO);
        }
    }

    /// Start the effects this frame called for and apply the running ones.
    /// Call after drawing, on the same frame.
    pub fn render(&mut self, frame: &mut Frame, app: &App) {
        let previous = self.last_buffer.replace(frame.buffer_mut().clone());
        for (effect, area) in &mut self.effects {
            let area = area.intersection(frame.area());
            effect.process(self.elapsed, frame.buffer_mut(), area);
        }
        // What starts now must not be charged for the wait for the key that
        // started it.
        for cue in std::mem::take(&mut self.cues) {
            if let Some((mut effect, area)) = start(cue, app, frame, previous.as_ref()) {
                effect.process(Duration::ZERO, frame.buffer_mut(), area);
                self.effects.push((effect, area));
            }
        }
        self.effects.retain(|(effect, _)| !effect.done());
    }

    /// Jump to the end of everything that is moving.
    pub fn finish(&mut self) {
        self.cues.clear();
        self.effects.clear();
        self.grade = None;
        self.hop = None;
        self.turn = None;
        self.shine = self.shine.map(|since| since.max(SHINE));
    }

    /// How long the next frame can wait for an event; `None` when nothing is
    /// moving and only an event can change the screen.
    pub fn next_frame_in(&self) -> Option<Duration> {
        if !self.effects.is_empty() {
            return Some(FRAME);
        }
        let grade = self.grade.map(|change| {
            if change.elapsed < GRADE_TRAVEL {
                FRAME
            } else {
                GAIN_SHOWN.saturating_sub(change.elapsed)
            }
        });
        let shine = self.shine.map(|since| {
            if since < SHINE {
                SHINE_FRAME
            } else {
                SHINE_EVERY.saturating_sub(since)
            }
        });
        let hop = self.hop.map(|_| SHINE_FRAME);
        let turn = self.turn.map(|_| FRAME);
        grade.into_iter().chain(shine).chain(hop).chain(turn).min()
    }
}

/// Text fading in from `color`. Mixed in RGB: the default goes around the
/// colour wheel, and turns grey into orange by way of pink.
fn fade_from(color: Color, timer: (u32, Interpolation)) -> Effect {
    fx::fade_from_fg(color, timer).with_color_space(ColorSpace::Rgb)
}

/// Content surfacing from the top down. `fade_from_fg` plays its pattern
/// backwards, so sweeps are given the opposite direction to the one seen.
fn appear(ms: u32) -> Effect {
    fade_from(theme().shadow_bg, (ms, Interpolation::QuadOut))
        .with_pattern(SweepPattern::down_to_up(8))
}

/// The effect for `cue` and the area it covers.
fn start(
    cue: Cue,
    app: &App,
    frame: &mut Frame,
    previous: Option<&Buffer>,
) -> Option<(Effect, Rect)> {
    let t = theme();
    let screen = frame.area();
    let quick = |ms: u32| (ms, Interpolation::QuadOut);
    Some(match cue {
        Cue::Welcome => (fx::coalesce(quick(700)), screen),
        Cue::ScreenOpened => (appear(350), screen),
        Cue::SemesterSwitched => (appear(300), dashboard_panel(app, screen)),
        Cue::Popup => (
            fade_from(t.text_secondary, quick(120)),
            previous
                .and_then(|before| changed_area(before, frame.buffer_mut()))
                .unwrap_or(screen),
        ),
        Cue::CourseSwitched => (
            fade_from(t.text_muted, quick(100)),
            course_panel(app, screen),
        ),
        Cue::CourseSecured => (
            fade_from(t.status_pass, quick(600)).with_pattern(SweepPattern::right_to_left(16)),
            summary_area(app, screen)?,
        ),
        Cue::SimulationToggled => (
            fade_from(t.status_target, quick(250)).with_pattern(SweepPattern::right_to_left(24)),
            screen,
        ),
        // The focused field is the only thing drawn in this colour.
        Cue::InputRejected => (
            fade_from(t.status_fail, quick(400)).with_filter(CellFilter::FgColor(t.input_active)),
            screen,
        ),
    })
}

/// Bounding box of the cells that differ: the popup that just opened.
fn changed_area(before: &Buffer, after: &Buffer) -> Option<Rect> {
    if before.area != after.area {
        return None;
    }
    let area = after.area;
    let (mut left, mut top, mut right, mut bottom) = (u16::MAX, u16::MAX, 0, 0);
    for y in area.top()..area.bottom() {
        for x in area.left()..area.right() {
            if before[(x, y)] != after[(x, y)] {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    (left < right).then(|| Rect::new(left, top, right - left, bottom - top))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Category, Evaluation};
    use ratatui::{Terminal, backend::TestBackend};

    struct Stage {
        terminal: Terminal<TestBackend>,
        transitions: Transitions,
        app: App,
    }

    impl Stage {
        /// A course with 40 in one of its two evaluations, already on screen.
        fn new() -> Self {
            let mut course = Course::new("Physics".to_string(), 55.0);
            let mut category = Category::new("Exams".to_string(), 100.0);
            category.evaluations = vec![
                Evaluation::with_grade("E1".to_string(), 40.0),
                Evaluation::new("E2".to_string()),
            ];
            course.categories.push(category);
            let mut app = App {
                selected_course: Some(0),
                selected_category: Some(0),
                ..Default::default()
            };
            app.courses_mut().push(course);
            let mut stage = Self {
                terminal: Terminal::new(TestBackend::new(120, 34)).unwrap(),
                transitions: Transitions::default(),
                app,
            };
            stage.frame(0);
            stage
        }

        fn frame(&mut self, elapsed_ms: u64) -> Motion {
            let motion = self
                .transitions
                .advance(&self.app, Duration::from_millis(elapsed_ms));
            self.terminal
                .draw(|frame| {
                    super::super::draw(frame, &self.app, &motion);
                    self.transitions.render(frame, &self.app);
                })
                .unwrap();
            motion
        }

        fn grade_second(&mut self, grade: f64) {
            self.app.courses_mut()[0].categories[0].evaluations[1].grade = Some(grade);
        }
    }

    /// The 256-colour palette turns motion off, so there is nothing to test.
    fn palette_has_motion() -> bool {
        matches!(theme().text_primary, Color::Rgb(..))
    }

    #[test]
    fn nothing_moves_at_rest() {
        let mut stage = Stage::new();
        assert_eq!(stage.transitions.next_frame_in(), None);
        assert!(stage.frame(5_000).grade.is_none());
        assert_eq!(stage.transitions.next_frame_in(), None);
    }

    #[test]
    fn a_popup_fades_in_and_the_fade_ends() {
        let mut stage = Stage::new();
        stage.app.screen = Screen::Settings;
        // The wait for the key must not use up the fade.
        stage.frame(5_000);
        assert_eq!(
            stage.transitions.next_frame_in().is_some(),
            palette_has_motion()
        );
        stage.frame(150);
        assert_eq!(stage.transitions.next_frame_in(), None);
    }

    #[test]
    fn a_new_grade_travels_and_then_settles() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        stage.grade_second(60.0);
        let first = stage.frame(5_000);
        assert_eq!(first.grade, Some(20.0));
        assert_eq!(first.gain, Some(30.0));

        let midway = stage.frame(100).grade.unwrap();
        assert!(midway > 20.0 && midway < 50.0, "{midway}");
        assert_eq!(stage.frame(300).grade, Some(50.0));

        // Only the gain is left on screen: no reason to redraw until it goes.
        assert!(stage.transitions.next_frame_in().unwrap() > FRAME);
        assert!(stage.frame(2_000).gain.is_none());
        assert_eq!(stage.transitions.next_frame_in(), None);
    }

    #[test]
    fn securing_a_course_is_celebrated_and_any_key_ends_it() {
        let mut stage = Stage::new();
        stage.grade_second(90.0);
        stage.transitions.advance(&stage.app, Duration::ZERO);
        assert_eq!(
            stage.transitions.cues.contains(&Cue::CourseSecured),
            palette_has_motion()
        );
        assert_eq!(stage.transitions.hop.is_some(), palette_has_motion());
        stage.transitions.finish();
        assert!(!stage.frame(0).hopping);
        assert_eq!(stage.transitions.next_frame_in(), None);
    }

    #[test]
    fn the_owl_hops_twice_and_lands() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        stage.grade_second(90.0);
        let step = HOP_STEP.as_millis() as u64;
        let hops = [0, step, step, step, step].map(|ms| stage.frame(ms).hopping);
        assert_eq!(hops, [true, false, true, false, false]);
        assert!(stage.transitions.hop.is_none());
    }

    #[test]
    fn the_light_crosses_the_wordmark_and_sleeps_until_the_next_pass() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        stage.app.screen = Screen::Home;
        assert_eq!(stage.frame(5_000).shine, Some(0.0));
        assert_eq!(stage.frame(700).shine, Some(0.5));

        // A key ends this pass; the next one still comes.
        stage.transitions.finish();
        assert_eq!(stage.frame(0).shine, None);
        let wait = stage.transitions.next_frame_in().unwrap();
        assert!(wait > Duration::from_secs(5), "{wait:?}");
        assert_eq!(stage.frame(wait.as_millis() as u64).shine, Some(0.0));

        stage.app.screen = Screen::Main;
        assert_eq!(stage.frame(0).shine, None);
    }

    #[test]
    fn opening_or_switching_a_semester_makes_it_appear() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        stage
            .app
            .semesters
            .push(crate::model::Semester::new("Next".to_string(), 1));
        let mut cues_after = |change: fn(&mut App)| {
            change(&mut stage.app);
            stage.transitions.advance(&stage.app, Duration::ZERO);
            stage.transitions.cues.clone()
        };
        let opened = [Cue::ScreenOpened];
        assert_eq!(cues_after(|app| app.show_home()), opened);
        assert_eq!(
            cues_after(|app| app.next_semester()),
            [Cue::SemesterSwitched]
        );
        assert_eq!(cues_after(|_| {}), []);
        assert_eq!(cues_after(|app| app.enter_semester()), opened);
    }

    #[test]
    fn a_side_list_turns_to_its_new_selection_and_stops() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        for name in ["B", "C", "D"] {
            stage
                .app
                .courses_mut()
                .push(Course::new(name.to_string(), 55.0));
        }
        stage.frame(0);
        stage.app.next_course();
        assert_eq!(stage.frame(5_000).turn, 1.0);
        let midway = stage.frame(80).turn;
        assert!(midway > 0.0 && midway < 1.0, "{midway}");
        assert_eq!(stage.frame(200).turn, 0.0);

        // From the first back to the last is one step, not three.
        stage.app.previous_course();
        stage.frame(0);
        stage.transitions.finish();
        stage.app.previous_course();
        assert_eq!(stage.app.selected_course, Some(3));
        assert_eq!(stage.frame(0).turn, -1.0);
    }

    #[test]
    fn a_screen_surfaces_from_the_top_down() {
        if !palette_has_motion() {
            return;
        }
        let mut stage = Stage::new();
        stage.app.show_home();
        stage.frame(0);
        stage.frame(60);
        let hidden = theme().shadow_bg;
        let buffer = stage.terminal.backend().buffer();
        // The border runs down the whole screen in a single colour.
        assert_ne!(buffer[(0, 1)].fg, hidden);
        assert_eq!(buffer[(0, 28)].fg, hidden);
    }

    #[test]
    fn turning_animations_off_stops_everything() {
        let mut stage = Stage::new();
        stage.app.animations = false;
        stage.app.screen = Screen::Help;
        stage.grade_second(90.0);
        assert!(stage.frame(0).grade.is_none());
        assert_eq!(stage.transitions.next_frame_in(), None);
        stage.app.screen = Screen::Home;
        assert!(stage.frame(0).shine.is_none());
        assert_eq!(stage.transitions.next_frame_in(), None);
    }

    #[test]
    fn the_fade_covers_only_what_the_popup_changed() {
        let before = Buffer::empty(Rect::new(0, 0, 20, 10));
        let mut after = before.clone();
        after[(4, 3)].set_symbol("a");
        after[(9, 6)].set_symbol("b");
        assert_eq!(changed_area(&before, &after), Some(Rect::new(4, 3, 6, 4)));
        assert_eq!(changed_area(&before, &before), None);
    }
}
