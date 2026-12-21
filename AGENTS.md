# Repository Guidelines

## Branching Strategy
- **`main`** is the only long-lived branch. Verified work lands there directly.
- Branch only for work that is large or risky enough to be broken half-way
  through. Naming convention: `feature/`, `fix/`, `docs/`, `chore/`
  (e.g., `feature/export-pdf`).
- Merge those with `--no-ff` and delete the branch afterwards.

## Project Intent & Mindset
Kalk is an academic dashboard TUI for any university or grading system.
It manages courses, tracks grades by categories, and calculates the exact score
needed to pass — all keyboard-driven in the terminal.
Defaults (not hard limits — every value is configurable): grade scale 0-100,
passing grade 55, rounding 0.5+ rounds up.
Ungraded evaluations always count as 0 (reflects real current standing).

## Project Structure and Module Organization
This repo follows a clean modular architecture with strict separation of concerns:
`Events → App (state/logic) → Model (domain) → Persistence (disk)` and `App → UI (rendering)`.

## Workflow Rules (Important)
- **Courses live inside a semester.** `App` holds `semesters` (never empty) and
  `selected_semester`; reach the active semester's courses through
  `app.courses()` / `app.courses_mut()`, never a bare field.
- **`Course::outcome()` is the single pass/fail verdict.** `ui/` renders it and
  must not re-derive it from `compute_grade()`.
- **0-100 is the only scale Kalk implements.** `round_grade` rounds to an
  integer, which is wrong for any scale with decimals, so `is_unsupported_scale`
  refuses another scale rather than accepting it and misjudging it. Supporting
  scales properly means making the scale a per-course value with its own decimal
  precision — do not lift the guard piecemeal.
- **The displayed grade is the floor, not an estimate** — ungraded evaluations
  count as zero. `Course::best_case_grade()` is the matching ceiling; never add
  a "worst case" metric, it is the number already on screen.
- **An unmet minimum always fails the course**, by a point when the average would
  have passed. While grades still to come could meet it (`still_open`) it blocks
  passing but does not touch the grade shown.
- **Ceilings are applied in one place.** `Course::apply_ceilings` lowers the
  grade for `CapFinalGrade` rules, global-exam caps and attendance shortfalls,
  wrapping `compute_grade` so every path through it is covered.
- **The import prompt and `ImportSchema` must say the same.** A new rule needs its
  field in the schema, in `share.rs`, in both prompts (shape and explanation) and
  in the preview; tests compare the prompts with the schema.
- **There is one solver for "what do I need": `model/plan.rs`.** It tries grades
  against `Course::passes()`, the same verdict shown on screen, and never does
  algebra on the rules. Never add a second way to compute a needed grade: a new
  rule in `compute_grade` is all it takes for recommendations to follow it.
- **A plan holds one grade per pending item**, equal unless a rule asks some
  category for more. `model/plan_tests.rs` checks plans on thousands of random
  courses; teach its `Dice` every new rule.
- **`ui/answer.rs` puts the answer into words** for every screen, and the grade
  form shows it for the grade being typed (`app/preview.rs`).
- **Nothing is saved during a simulation.** `persist` is a no-op while
  `App.simulation` is set; anything that reads saved data (export) must use
  `real_semesters()`, and actions whose result would be lost refuse to run.
- **A `data.json` that fails to load is copied aside before anything is
  saved**, and saving is blocked if the copy fails. Never fall back to an empty
  library that the next save writes over the user's data.
- **`data.json` is versioned.** Changing the on-disk shape means bumping
  `DATA_SCHEMA_VERSION` and extending `migrate()` in `persistence.rs`.
- **Domain logic lives in `model/`** — grade calculations, averages, weight validation, needed-grade formulas. Never put math in `ui/`.
- **`ui/` only renders** — it reads state from `App` and formats for display. No mutations, no calculations beyond formatting strings.
- **Text fields edit through `App::edit_focused_text`.** It owns the cursor
  (`tui-input`) and the per-field character filter; never push to an `edit_*`
  string from `events.rs`.
- **Motion is render-only.** `ui/transitions.rs` compares each frame with the
  last and hands `draw` a `Motion`; it must never change `App` state, and it
  stays off when `App.animations` is false or the palette fell back to 256
  colours. The main loop blocks until an event unless `next_frame_in` asks for
  a frame, and any key ends what is running. At rest only the light on the
  wordmark may move, and it sleeps between passes: never redraw continuously.
- **The course panel is one list of rows.** `app/cursor.rs` owns the cursor:
  `focus` says whether it is on a category or an evaluation. Code that adds or
  removes rows ends with `settle_cursor()`.
- **`Course::path_to_pass()` answers "what do I need"**, plan included;
  `outcome()` stays the verdict on the grade as it is today.
- **A number that cannot be read is rejected, never defaulted.** Forms read
  through `read_percent` / `read_count` (`app/numbers.rs`), which keep the form
  open on the field at fault.
- **Every popup ends in a keybinding hint** rendered by `ui/keyhints.rs`. Never
  hand-roll one, and never bake the key into an i18n string — the key belongs to
  the code, the label to the translation.
- **`app/mod.rs` coordinates** — holds state, navigation, getters, delegates to `model/` for domain logic and `persistence.rs` for disk I/O.
- **`events.rs` dispatches** — maps key presses to `App` methods. No business logic here.
- **`main.rs` is bootstrap only** — terminal setup, panic hooks, main loop. Nothing else.
- **Errors must be visible to the user** — use `app.set_status(msg)` instead of `eprintln!`. The user cannot see stderr in alternate screen mode.
- **i18n is mandatory** — all user-facing text must go through `i18n/`. Add the field to `Messages` in `i18n/mod.rs` and a value to both `i18n/en.rs` and `i18n/es.rs`. Never hardcode display strings in other modules.
- **`is_passing()` always receives `passing_grade`** as parameter — never use `DEFAULT_PASSING_GRADE` for comparisons outside of initialization.

## License Header
Every `.rs` source file (including test files) must start with this exact AGPL header:
```rust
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
```

## Build, Test, and Development Commands
**NEVER run these commands without explicit permission from the user.**
Always ask the user to run them. Use `nix develop -c` prefix for all Cargo commands:
- `nix develop -c cargo check -j 2`
- `nix develop -c cargo clippy -j 2`
- `nix develop -c cargo test -j 2`

## Coding Style and Naming Conventions
- Rust: `rustfmt` defaults (4-space indent).
- Naming: `snake_case` (functions/variables), `PascalCase` (types/enums), `SCREAMING_SNAKE_CASE` (constants).
- Keep functions short and focused. Use section separators (`// ===...`) to organize large files.
- Prefer passing parameters over accessing global/hardcoded constants for flexibility.
- Run `nix develop -c cargo clippy -j 2` before committing — zero warnings policy.
- **No dead code** — if code is no longer used, delete it. Do not leave commented-out code, unused functions, unused imports, or orphaned helpers. Dead code is not acceptable; remove it immediately.

## Testing Guidelines
- Model tests live in `model/tests.rs`, included via `#[cfg(test)] mod tests;` in `model/mod.rs`.
- Small self-contained tests (e.g., path existence, config defaults) may remain inline in their module.
- Keep tests deterministic — no filesystem or network dependencies.
- Test domain logic in `model/` thoroughly (calculations, edge cases, validation).
- Use `nix develop -c cargo test -j 2` to run.
- **File size limit** — the goal is to avoid spaghetti code (everything in one file) and keep files easy to read and maintain for both humans and AI:
  - **~600 lines (ideal)**: aim for this as the default target.
  - **~800 lines (soft limit)**: acceptable when the file is cohesive and splitting would be forced or artificial. Must be justified.
  - **~900 lines (hard limit)**: absolute maximum. Never exceed this. If a file approaches 900 lines, split it.
  - Do **not** split files just to hit 600 if the split would be unnatural or create unnecessary indirection.

## Commit Guidelines
- **NEVER create commits unless the user explicitly asks.**
- See **Branching Strategy**: verified work goes to `main`; only large or risky
  work gets its own branch.
- Use **Conventional Commits**:
  - `feat:` new features
  - `fix:` bug fixes
  - `refactor:` code restructuring without behavior change
  - `docs:` documentation only
  - `chore:` maintenance, dependencies, config
  - `test:` adding or fixing tests
  - `style:` formatting, no logic change
- Commit body should list concrete changes as bullet points.
- Example:
  ```
  refactor: centralize grade calculation in model

  - Move needed_grade_for_evaluation from ui.rs to model.rs
  - Fix is_passing to receive passing_grade as parameter
  - Add status_message for user-visible errors
  ```

## Releases
- Bump `version` in `Cargo.toml` (and `Cargo.lock`), commit, then push an
  annotated tag `vX.Y.Z`: its message becomes the release notes.
- `.github/workflows/release.yml` builds, tests and leaves a **draft** release;
  the user publishes it. It fails if the tag and `Cargo.toml` disagree.
- Package names carry no version, so the download links in the README always
  point to the latest release. Never move a tag that has been pushed.

## Dependencies
Do not add dependencies without discussing with the user first.

## Safety Rules
- **NEVER remove or simplify existing code just to fix a diagnostic.** Complete, mostly correct code is more valuable than perfect code that breaks functionality.
- **NEVER break existing functionality.** Before modifying a function, understand all its callers and side effects.
- When debugging, address the root cause — do not patch symptoms.

## Extra
- The README GIFs are recorded, never edited: after a visible UI change, build
  the release binary and run `assets/demo/record.sh`. The demo itself is
  `assets/demo/demo.tape`, with made-up courses next to it.
- NEVER use emojis in code or commit messages.
- Persistence uses atomic writes (write to `.tmp`, then `rename`) to prevent data corruption.
- The `TerminalGuard` RAII pattern in `main.rs` ensures terminal restoration even on panic — do not bypass it.
- Templates are regenerated when the language changes — they are not persisted, only user templates are.