# HelmCraft Help

HelmCraft is the owner's cockpit: it reads the databases of the other back-office crafts,
read-only, and shows treasury and runway, people and AZG compliance, delivery risk and a board
briefing, with snapshots over time.

## Get Started

### First steps

1. **Start the window** with `.\start.ps1`. The Overview opens.
2. **Check Data sources**: which craft databases were found, and which read as zero.
3. **Read Treasury & runway**: cash comes from the BuchCraft bank account.
4. **Open the Board briefing** and export it as Markdown for the team.
5. **Save a snapshot** at each month end to compare later in Snapshot history.

## Functions

- **Pages**: Overview, Treasury, People, Compliance (AZG), Risk & Delivery, Projects, Briefing,
  Snapshot history, Data sources, Settings.
- **Read-only telemetry** from BillCraft, SpendCraft, TeamCraft, HireCraft, GainCraft, TaskCraft,
  AssetCraft, ContractCraft, DeskCraft, BuchCraft and FormCraft.
- **Cash-flow forecast** and runway.
- **Board briefing** with key metrics, risks, recommendations and provenance.
- **Snapshots** saved, listed, exported as CSV and deleted.
- **Provenance**: a missing or empty source reads zero and is listed as such.

## Usage (GUI, CLI & MCP)

### In the window

Switch pages from the navigation rail, the View menu or Alt+1 to Alt+9. KPI cards open the page
that owns the metric. Ctrl+K opens the command palette.

Window > Chat (Ctrl+J) opens the chat dock: ask about the cockpit in plain words ("what is our
runway?"). It answers from the helm tools; reading tools run directly, anything that saves,
deletes, exports or changes the treasury setting waits for your Allow. The model is the one in
Window > LLM & Chat Settings (local Ollama or LM Studio by default; a cloud provider shows a banner
and asks once before sending). View > Interface Theme picks a skin.

### CLI

```powershell
helmcraft status
helmcraft briefing
helmcraft forecast
helmcraft save-snapshot
```

`helmcraft <command> --help` shows the arguments of each command.

### MCP

`helmcraft mcp` (or `.\start.ps1 -Mcp`) serves `helm_status`, `helm_refresh`,
`helm_board_briefing`, `helm_cashflow_forecast`, `helm_snapshot_save`, `helm_snapshot_list`,
`helm_export_briefing`, `helm_sources`, `helm_projects` and more.

## Tips & Tricks

- Look at Data sources first when a number looks wrong; it says where each figure came from.
- Save a snapshot at every month end; trends need history.
- Click a KPI card to jump to the page behind it.
- Export the briefing as Markdown and paste it into the board pack.
- Use `helm_set_cash` only when BuchCraft is not yet in use, and say so in the briefing.

## Common Pitfalls & Safety

- **A zero can mean "not measured".** A missing database reads zero; the window and the briefing
  say when cash or AZG were not measured. A green zero is not a compliance finding.
- **A demo BuchCraft ledger is reported and ignored** as treasury.
- **HelmCraft only reads** the other databases; fix data in the app that owns it.
- **Net bank flow is movement, not cash**; cash is the BuchCraft bank balance.
- **Snapshots can be deleted**; export them before you clean up.

## Planned Extensions

No open items in `docs/TIERED_PLAN.md` (as of 2026-12-13). The PRD notes that HelmCraft does not
replace Geckoboard or Baremetrics.

## Other Crafts

- Reads, never writes: BillCraft, SpendCraft, TeamCraft, HireCraft, GainCraft, TaskCraft,
  AssetCraft, ContractCraft, DeskCraft, BuchCraft and FormCraft databases.
- **SMBCraft** embeds HelmCraft as its CEO cockpit.
