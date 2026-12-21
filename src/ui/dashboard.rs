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

//! The dashboard on Home: where to start, then every course with the hardest
//! to pass first, then how the semesters compare.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin, Rect},
    style::{Modifier, Style},
    text::{Line, Span},
    widgets::{Bar, BarChart, BarGroup, Block, Borders, Paragraph},
};

use super::course_summary::{draw_number, joined, needed_scope, path_color};
use super::helpers::{fmt_grade, focused_border_style, truncate};
use super::home::draw_empty_semester;
use super::owl::{Mood, OWL_HEIGHT, OWL_WIDTH, draw_owl};
use super::scale::{BLOCK, scale};
use super::theme::theme;
use super::transitions::Motion;
use super::wordmark::{WORDMARK_HEIGHT, draw_wordmark};
use crate::app::App;
use crate::i18n::Messages;
use crate::model::{Course, MAX_GRADE, PathToPass, SemesterMetrics, cumulative_average};

/// Widest the headline and the list grow; past it they only spread apart.
const CONTENT_MAX_WIDTH: u16 = 96;
/// The headline, its digits and the figures under them.
const HEADLINE_ROWS: u16 = 4;
const NAME_MAX: usize = 24;
const BAR_WIDTH: std::ops::RangeInclusive<usize> = 10..=32;
/// Rows of the semester chart: its title, the bars, and their names.
const CHART_ROWS: u16 = 8;
const CHART_BAR_WIDTH: u16 = 7;

pub(super) fn draw_dashboard(frame: &mut Frame, app: &App, motion: &Motion, area: Rect) {
    let t = theme();
    let semester = app.current_semester();
    let block = Block::default()
        .title(format!(" {} ", semester.name))
        .borders(Borders::ALL)
        .border_type(t.border_type)
        .border_style(focused_border_style(false));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    if semester.courses.is_empty() {
        draw_empty_semester(frame, app, motion, inner);
        return;
    }

    let inner = inner.inner(Margin::new(2, 0));
    let content = Rect {
        width: inner.width.min(CONTENT_MAX_WIDTH),
        ..inner
    };
    // A blank row on top only when it costs nothing.
    let mut rest = below(content, u16::from(content.height > 20));

    let order = semester.by_urgency();
    let first = order.first().map(|&i| &semester.courses[i]);
    if let Some(first) = first {
        draw_headline(frame, app, &semester.metrics(), first, rest);
        rest = below(rest, HEADLINE_ROWS + 1);
    }

    let courses: Vec<&Course> = order.iter().map(|&i| &semester.courses[i]).collect();
    let used = draw_courses(frame, app, &courses, rest);
    rest = below(rest, used + 1);

    if rest.height >= CHART_ROWS && draw_chart(frame, app, rest) {
        rest = below(rest, CHART_ROWS);
    }

    // The wordmark takes what is left, and only with air around it.
    if rest.height >= WORDMARK_HEIGHT + 4 {
        let area = Rect {
            width: inner.width,
            ..rest
        };
        draw_wordmark(frame, area, motion.shine);
    }
}

/// `area` without its first `rows` rows.
fn below(area: Rect, rows: u16) -> Rect {
    let rows = rows.min(area.height);
    Rect {
        y: area.y + rows,
        height: area.height - rows,
        ..area
    }
}

// =============================================================================
// Headline
// =============================================================================

/// The average in big digits, where to start, and the owl's opinion of the
/// course that needs it most.
fn draw_headline(
    frame: &mut Frame,
    app: &App,
    metrics: &SemesterMetrics,
    first: &Course,
    area: Rect,
) {
    let m = app.messages();
    let t = theme();
    let path = first.path_to_pass();
    let color = path_color(&path);
    let started = metrics.graded_evaluations > 0;

    let area = Rect {
        height: area.height.min(HEADLINE_ROWS),
        ..area
    };
    let average = metrics.average.filter(|_| started);
    let mut text = draw_number(frame, average.map(Course::round_grade), color, area);

    let headline = Line::styled(
        headline(first, &path, started, m),
        Style::default().fg(color).add_modifier(Modifier::BOLD),
    );
    if text.width >= headline.width() as u16 + OWL_WIDTH + 2 {
        let mood = if started {
            Mood::of(first, &path)
        } else {
            Mood::Asleep
        };
        let perch = Rect {
            height: area.height.min(OWL_HEIGHT),
            ..area
        };
        draw_owl(frame, mood, color, false, perch);
        text.width -= OWL_WIDTH + 2;
    }

    let muted = Style::default().fg(t.text_muted);
    let plain = Style::default().fg(t.text_secondary);
    let width = usize::from(text.width);

    let mut average = Vec::new();
    if let (true, Some(now)) = (started, metrics.average) {
        let mut range = format!("{} {}", m.metric_average, fmt_grade(now));
        if let Some(best) = metrics.best_case.filter(|best| best - now > 0.05) {
            range.push_str(&format!(" \u{2192} {}", fmt_grade(best)));
        }
        average.push(Span::styled(range, plain));
        if metrics.weighted {
            average.push(Span::styled(m.metric_average_weighted, muted));
        }
    }
    if app.semesters.len() > 1
        && let Some(cumulative) = cumulative_average(&app.semesters)
    {
        let text = format!("{} {}", m.metric_cumulative, fmt_grade(cumulative));
        average.push(Span::styled(text, muted));
    }

    // What fits least is dropped from the right: good news can wait.
    let counts = [
        (metrics.counts.in_play, m.metric_in_play, t.status_info),
        (metrics.counts.lost, m.count_lost, t.status_fail),
        (metrics.counts.secured, m.count_secured, t.status_pass),
    ]
    .into_iter()
    .filter(|(count, ..)| *count > 0)
    .map(|(count, label, color)| {
        Span::styled(format!("{label} {count}"), Style::default().fg(color))
    })
    .collect();

    let mut progress = vec![Span::styled(
        format!(
            "{}/{} {}",
            metrics.graded_evaluations, metrics.total_evaluations, m.metric_evaluations
        ),
        muted,
    )];
    if let (Some(at_risk), Some(total)) = (metrics.credits_at_risk, metrics.total_credits) {
        progress.push(Span::styled(
            format!("{} {at_risk}/{total}", m.metric_credits_at_risk),
            muted,
        ));
    }

    let lines = vec![
        headline,
        joined(average, width),
        joined(counts, width),
        joined(progress, width),
    ];
    frame.render_widget(Paragraph::new(lines), text);
}

fn headline(first: &Course, path: &PathToPass, started: bool, m: &Messages) -> String {
    match path {
        _ if !started => m.home_blank.to_string(),
        PathToPass::Reachable { .. } | PathToPass::GlobalExam { .. } => {
            format!("{} {}", m.home_start_with, first.name)
        }
        PathToPass::OutOfReach => m.home_decided.to_string(),
        PathToPass::Secured | PathToPass::NoEvaluations => m.home_all_secured.to_string(),
    }
}

// =============================================================================
// Courses
// =============================================================================

/// One row per course: grade, scale, mood, and what it takes to pass.
/// Returns how many rows it took.
fn draw_courses(frame: &mut Frame, app: &App, courses: &[&Course], area: Rect) -> u16 {
    let m = app.messages();
    let t = theme();
    let height = usize::from(area.height);
    if height == 0 {
        return 0;
    }

    let paths: Vec<PathToPass> = courses.iter().map(|c| c.path_to_pass()).collect();
    let needs: Vec<String> = courses
        .iter()
        .zip(&paths)
        .map(|(course, path)| what_it_takes(course, path, m))
        .collect();

    let width = usize::from(area.width);
    let longest = |texts: &mut dyn Iterator<Item = usize>| texts.max().unwrap_or(0);
    let name_width = longest(&mut courses.iter().map(|c| c.name.chars().count())).min(NAME_MAX);
    let need_width = longest(&mut needs.iter().map(|n| n.chars().count()));
    // Accent, name, grade; then what fits, the most telling first.
    let mut room = width.saturating_sub(2 + name_width + 5);
    let mut take = |wanted: usize| {
        let fits = room >= wanted;
        if fits {
            room -= wanted;
        }
        fits
    };
    let has_need = take(need_width + 2);
    let has_mood = take(usize::from(OWL_WIDTH) + 2);
    let bar_width = room.saturating_sub(2).min(*BAR_WIDTH.end());
    let has_bar = bar_width >= *BAR_WIDTH.start();

    // A row of air between courses while they all still fit.
    let step = if 2 * courses.len() <= height + 1 {
        2
    } else {
        1
    };
    let visible = if courses.len() > height {
        height - 1
    } else {
        courses.len()
    };

    let mut lines = Vec::new();
    for ((course, path), need) in courses.iter().zip(&paths).zip(needs).take(visible) {
        if step == 2 && !lines.is_empty() {
            lines.push(Line::default());
        }
        let color = path_color(path);
        let tint = Style::default().fg(color);
        let grade = course
            .final_grade()
            .filter(|_| course.has_any_grade())
            .map_or("\u{2013}".to_string(), |g| {
                format!("{:.0}", Course::round_grade(g))
            });
        let name = truncate(&course.name, name_width);
        let mut spans = vec![
            Span::styled("\u{258E} ", tint),
            Span::styled(
                format!("{name:<name_width$}"),
                Style::default().add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!(" {grade:>3} "), tint),
        ];
        if has_bar {
            let (grade, ceiling) = (course.final_grade(), course.best_case_grade());
            spans.push(Span::raw(" "));
            spans.extend(
                scale(
                    grade.unwrap_or(0.0),
                    course.passing_grade,
                    ceiling.unwrap_or(0.0),
                    color,
                    BLOCK,
                    bar_width,
                )
                .spans,
            );
            spans.push(Span::raw(" "));
        }
        if has_mood {
            spans.push(Span::raw(" "));
            spans.extend(Mood::of(course, path).face(color));
            spans.push(Span::raw(" "));
        }
        if has_need {
            spans.push(Span::styled(format!("  {need}"), tint));
        }
        lines.push(Line::from(spans));
    }
    if courses.len() > visible {
        lines.push(Line::styled(
            format!("\u{2026} {} {}", courses.len() - visible, m.metric_more),
            Style::default().fg(t.text_muted),
        ));
    }

    let used = lines.len() as u16;
    frame.render_widget(Paragraph::new(lines), area);
    used
}

fn what_it_takes(course: &Course, path: &PathToPass, m: &Messages) -> String {
    match path {
        PathToPass::NoEvaluations => m.no_evaluations.to_string(),
        PathToPass::Secured => m.word_secured.to_string(),
        PathToPass::Reachable { grade, open, .. } => {
            let scope = truncate(&needed_scope(course, *open, m), 20);
            format!("{:.0} {scope}", grade.ceil())
        }
        PathToPass::GlobalExam { grade: Some(grade) } => {
            format!("{:.0} {}", grade.ceil(), m.in_the_global)
        }
        PathToPass::GlobalExam { grade: None } => m.global_exam.to_string(),
        PathToPass::OutOfReach => m.metric_lost.to_string(),
    }
}

// =============================================================================
// Semesters
// =============================================================================

/// The average of each semester as a column. Returns whether it was drawn: it
/// says nothing until there are two to compare.
fn draw_chart(frame: &mut Frame, app: &App, area: Rect) -> bool {
    let t = theme();
    let averages: Vec<(usize, f64)> = app
        .semesters
        .iter()
        .enumerate()
        .filter_map(|(i, s)| Some((i, cumulative_average(std::slice::from_ref(s))?)))
        .collect();
    let columns = usize::from(area.width / (CHART_BAR_WIDTH + 2));
    if averages.len() < 2 || columns < 2 {
        return false;
    }

    let bars: Vec<Bar> = averages
        .iter()
        .skip(averages.len().saturating_sub(columns))
        .map(|&(i, average)| {
            let color = if i == app.selected_semester {
                t.status_info
            } else {
                t.border_unfocused
            };
            let name = truncate(&app.semesters[i].name, CHART_BAR_WIDTH.into());
            Bar::with_label(name, average.round() as u64)
                .style(Style::default().fg(color))
                .value_style(
                    Style::default()
                        .fg(t.shadow_bg)
                        .bg(color)
                        .add_modifier(Modifier::BOLD),
                )
        })
        .collect();

    let title = Line::styled(
        app.messages().metric_trend,
        Style::default()
            .fg(t.text_muted)
            .add_modifier(Modifier::BOLD),
    );
    let [heading, chart] =
        Layout::vertical([Constraint::Length(1), Constraint::Length(CHART_ROWS - 2)]).areas(area);
    frame.render_widget(title, heading);
    frame.render_widget(
        BarChart::default()
            .data(BarGroup::default().bars(&bars))
            .max(MAX_GRADE as u64)
            .bar_width(CHART_BAR_WIDTH)
            .bar_gap(2)
            .label_style(Style::default().fg(t.text_muted)),
        chart,
    );
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_never_leaves_the_area() {
        let area = Rect::new(2, 3, 10, 5);
        assert_eq!(below(area, 2), Rect::new(2, 5, 10, 3));
        assert_eq!(below(area, 9), Rect::new(2, 8, 10, 0));
    }
}
