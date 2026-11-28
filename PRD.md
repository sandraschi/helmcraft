# HelmCraft PRD - From Static Radar to Executive Cockpit

Status: executing (2026-11-12)
Repo: `D:\Dev\repos\helmcraft`
Owner: fleet

## Problem

The v0.1.0 window is a static three-column readout. It has no menu bar, no
navigation, no click-through, no readable type scale, no theme control and no
working actions. Several numbers are hardcoded fallbacks presented as live
telemetry, and the AZG violation count reads 0 while `teamcraft.db` holds three
uncleared violations. The window is not usable as a cockpit.

## Goal

A desktop executive cockpit whose every number is traceable to a local craft
database (or explicitly marked as not configured), with the full Craft Menu Bar
Standard, click-through navigation, dark/light themes, readable fonts, snapshot
history and exportable board briefing.

## Tiers

### Tier 1 - Truthful data (must ship first)

- `helmcraft-store` reads every craft database with real queries; no fake
  fallback values when a database exists and is empty.
- AZG violations come from `teamcraft.violations` (`cleared_at IS NULL`).
- Burn is `teamcraft` payroll + `spendcraft` reimbursed expenses (90 day mean).
- MRR/ARR from `gaincraft` active account ARR (or `billcraft` subscriptions
  when present).
- Treasury cash is the closing balance of BuchCraft's bank account
  (meta `bank_account`, otherwise 2800) when that book is real. A demo
  ledger is ignored. `HELMCRAFT_CASH_CENTS` or the app setting is the
  fallback, and the UI says "not configured" until one of those exists.
  The sum of `bank_tx` is movement, and it is not this figure.
- Every metric carries provenance: live source, derived, or not configured.
- Snapshot save/list/delete, board briefing export, cashflow forecast.

### Tier 2 - Usable window (must ship with Tier 1)

- `craft-biz-ui` shell: menu bar (File, Edit, View, Cockpit, Window, Help),
  navigation rail, command palette (Ctrl+K), status bar, toasts, zoom.
- Segoe UI font chain via `theme::install_fonts`; body 14.5 pt, headings 21 pt.
- Dark/light theme toggle, persisted with window settings.
- Click-through: KPI cards and action items open their detail page; View menu
  and Alt+1..9 shortcuts switch pages.
- Pages: Overview, Treasury, People, Compliance, Risk & Delivery, Briefing,
  Snapshots, Data Sources, Settings.

### Tier 3 - Depth and polish

- Sortable/filterable tables for employees, violations, receivables, at-risk
  accounts, blocked issues, snapshots and sources.
- Snapshot comparison against current live values.
- Export board briefing (Markdown) and snapshot history (CSV) to disk.
- Help suite: keyboard shortcuts, project docs (README/PRD/CHANGELOG),
  licenses, about; every tool reachable from the palette.
- `--smoke` runs the status tool plus menu parity and tofu checks; coverage
  test asserts every advertised tool has a place in the window.

## Acceptance

- `cargo test --workspace` green.
- `cargo clippy --workspace --all-targets -- -D warnings` green.
- `start.ps1 -Smoke` green.
- Window opens with menu bar, 9 navigable pages, readable text, theme toggle,
  snapshot save/export actions that write real files.
- No fabricated metric: empty source reads zero and shows the source status.
