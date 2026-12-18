# RTrack – Feature Roadmap & Milestones

Dec 14, 2026 · @Fabian Darga

## Milestone 1a — Audit & Extract

Before deleting anything, review the dead code for feature ideas, patterns, and data structures worth carrying into Milestone 2.

- [x] Walk through `src/actions/display_mode.rs` — document the old UI loop, any modes or keybindings that were planned but not carried over
- [x] Walk through `src/ui/input.rs` — extract the input parsing logic (`parse_time`, time format expectations), prompt flows (`prompt_create_track`, `select_*` functions) and note what M2 can reuse or reimplement
- [x] Walk through `src/types/arguments.rs` — record the planned CLI flags and subcommands for M2's CLI task
- [x] Walk through `src/search/queries.rs` — verify the DateQuery API and note how it should wire into the M2 search mode
- [x] Check commented-out code in `main.rs` for any feature flows or entry points that were planned
- [x] Write findings into M2 task descriptions (or a short notes file) so nothing is lost when the code is deleted

### Findings from Audit

**Planned modes** (from old `main.rs` lines 81–162 and `types/mode.rs`):

- **Add** — manual time entry: track selection → duration input → message → store. `TimeEntry::from_date()` was the constructor. The `Mode::Add` variant already exists in `types/mode.rs`.
- **ShowLast** — fetch last N entries, print table. Hardcoded `limit = 3`.
- **Search** — date-range search using `DateQuery` + `time_entries::find_by_dates()`. UI prompt was `input::choose_date()` with format `"YYYY-MM-DD"` or range `"from:to"`.
- **Stop** — already reimplemented in the new event loop.

**Reusable infrastructure** (disconnected but functional):

| File | Function / Struct | Status | M2 reuse |
| --- | --- | --- | --- |
| `search/queries.rs` | `DateQuery` struct | Working | Wire into Search mode |
| `store/time_entries.rs:37` | `find_by_dates()` | Working | Search + List modes |
| `store/time_entries.rs:62` | `sort_by_timestamp_asc()` | Working | List mode sorting |
| `store/timers.rs:43` | `get_timer_by_id()` | Working | Timer lookup |
| `ui/input.rs:66` | `choose_date()` | Working | Search mode date prompt |
| `ui/input.rs:86` | `parse_time()` | Working | Add mode time input |

**CLI design** (from `types/arguments.rs` and `arguments.rs`):

- Planned flags: `--track`, `--message`, `--time`, `--index`, `--display`
- Pattern: CLI args bypass interactive prompts when provided, fall back to UI otherwise

**Mode variants already in `types/mode.rs`** (do not need to be added for M2): `Add`, `Search`, `ShowLast`. Only `List` needs a new variant.

## Milestone 1b — Delete & Clean

With the audit done, remove the dead code and get to a clean zero-warning baseline.

- [x] Remove `src/actions/` module entirely (old `display_mode.rs`, `track_actions.rs`, `mod.rs`)
- [x] Remove unused functions in `src/ui/input.rs` (or the whole file if nothing is reused)
- [x] Clean up unused imports (`print_timer_table`, `track_actions::*`, `display_mode::*`, `StopTimer`)
- [x] Remove unused variables (`_timers`, `_now`)
- [x] Handle unhandled `write!()` Result values
- [x] Remove or gate unused dependencies (`clap`, `tui`) in `Cargo.toml`
- [x] Clean up commented-out code in `main.rs`
- [x] Get to zero compiler warnings
- [x] Review what the current branch (`feat/add-current-timer-list`) changed vs `main` and verify nothing was lost
- [ ] Merge cleaned-up branch into `main`

## Milestone 2 — Core Missing Features

The UI already shows hints for `[l] list`, `[r] search`, `[a] add` but none are implemented. The search infrastructure (DateQuery, tantivy indexing) exists but is disconnected from the UI.

- [x] **List all timer log entries** — new mode (`` `Mode::List` — new variant needed in `types/mode.rs`) showing all completed `TimeEntry` records, paginated, sorted newest-first. Reuse `store/time_entries.rs:37` `find_by_dates()` for fetching and `sort_by_timestamp_asc()` at line 62 for ordering. ``
- [x] **Search / filter entries** — new mode (`` `Mode::Search` — variant already exists in `types/mode.rs`) wired to the existing `DateQuery` struct in `search/queries.rs` and tantivy full-text index; use `store/time_entries.rs:37` `find_by_dates()` for date-range queries and `ui/input.rs:66` `choose_date()` for the date prompt (supports `"YYYY-MM-DD"` and `"from:to"` range format). Filter by track name, date range, free-text in messages. ``
- [x] **Manually add a time entry** — new mode (`` `Mode::Add` — variant already exists in `types/mode.rs`) with prompts for track, message, start time, end time / duration; validate and persist. Reuse `ui/input.rs:86` `parse_time()` for time input parsing (accepts plain integer strings). The old flow used `TimeEntry::from_date()` as constructor. ``
- [x] Wire the `[l]`, `[r]`, `[a]` hotkeys in display mode to the new modes
- [x] Hook up CLI argument parsing (`` `clap` / `ArgumentParser` stub in `types/arguments.rs`) so users can run e.g. `rtrack list --track work --from 2026-12-01`. Planned flags from audit: `--track`, `--message`, `--time`, `--index`, `--display`. Pattern: CLI args bypass interactive prompts when provided, fall back to UI otherwise. ``

## Milestone 2b — Update crossterm (0.25 → 0.29)

Smallest dependency migration. Mostly mechanical API changes in `src/ui/`, `src/main_loop.rs`, and mode renderers.

- [x] Bump `crossterm` to 0.29 in `Cargo.toml`
- [x] Fix breaking API changes in event handling and styling
- [x] Verify zero warnings and test all TUI modes

## Milestone 2c — Update uuid (0.8 → 1.x)

Contained migration affecting only `src/store/timers.rs`.

- [x] Bump `uuid` to 1.x in `Cargo.toml`
- [x] Update `Uuid::new_v4()` call and feature flags (`v4` + `serde`)
- [x] Verify timer creation still works

## Milestone 2d — Replace pallet, update tantivy and sled

Largest migration. The `pallet` crate is unmaintained (last release 2021) and locks tantivy to 0.16 and sled to 0.34. Remove it and use tantivy (→ 0.27) and sled (→ 1.0 or alternative) directly.

- [x] Remove `pallet` dependency
- [x] Replace `DocumentLike` derives on `TimeEntry` and `Timer` with direct tantivy schema definitions
- [x] Rewrite `src/store/time_entries.rs` — build index, add/search/query without pallet
- [x] Rewrite `src/store/timers.rs` — storage and retrieval without pallet
- [x] Update tantivy to 0.27 and sled to latest stable (or evaluate alternatives like redb)
- [x] Verify all store operations: add, search, list, delete

## Milestone 3 — 15-Minute Check-in System

A structured work-logging tool: every 15 minutes the user is prompted for two inputs — what was done, and what is planned next. At the end of the day, produce a summary report. Sessions can be paused and resumed freely (breaks, evening continuation).

### Session lifecycle

- [x] New mode `Mode::CheckIn` with its own state: a list of 15-min entries, session start time, pause/resume timestamps
- [x] `[start]` begins a session, starts the first 15-min countdown
- [x] Every 15 minutes: prompt "What did you do?" and "What's next?" — store both as a `CheckInEntry { done: String, next: String, timestamp: DateTime }`
- [ ] `[pause]` stops the countdown, records a break start; `[resume]` restarts it, keeping remaining time in the current interval
- [x] `[stop]` ends the session and triggers the report

### Persistence

- [ ] Store check-in sessions so they survive app restarts (sled or file-based, consistent with existing stores)
- [ ] On launch, detect an open (not stopped) session and offer to resume it
> Note: Persistence and pause/resume deferred. Current implementation uses in-memory state with same-day continuation via report filtering.

### End-of-day report

- [x] Generate a plain-text summary: date, total work time (excluding breaks), number of intervals completed
- [x] List each interval's "done" entry chronologically
- [ ] Optionally group by track if the session was associated with one
- [x] Print to terminal and/or write to a file

## Milestone 4 — Pomodoro Timer

A classic Pomodoro mode as an alternative to the 15-minute system. Can share the same session/report infrastructure from Milestone 3.

### Core Pomodoro cycle

- [ ] New mode `Mode::Pomodoro` — 25-min work / 5-min short break / 15-min long break (after every 4th pomodoro)
- [ ] Display a countdown timer in the terminal with the current phase (Work, Short Break, Long Break) and pomodoro count (e.g. 3/4)
- [ ] Prompt for a short note at the end of each work phase ("What did you accomplish?")
- [ ] Audio or terminal bell notification when a phase ends

### Configuration

- [ ] Allow custom durations (work, short break, long break, pomodoros before long break) — defaults to standard 25/5/15/4
- [ ] Store preferences in the existing config directory

### Session management

- [ ] Reuse Milestone 3's pause/resume and persistence logic — a Pomodoro session can be cancelled mid-work and resumed later
- [ ] Track completed pomodoros per session

### Reporting

- [ ] Extend the end-of-day report to include Pomodoro stats: total pomodoros completed, total focused time, notes per pomodoro
- [ ] Integrate with the same time entry store so Pomodoro work shows up in search and list views (Milestone 2)
