# HelmCraft v0.2.0

**Pre-release**, because the README has no Implemented / Partial / Planned feature matrix yet.

Changes since v0.1.0.

## What is new

- Nine cockpit pages: Overview, Treasury, People, Compliance, Risk & Delivery, Briefing, Snapshots, Data Sources, Settings.
- Running projects from TaskCraft: a delivery page, a board, the `helm_projects` tool and the `projects` command.
- Treasury cash is the closing balance of BuchCraft's bank account.
- Empty source databases no longer produce invented cash, burn, ARR or headcount figures.
- Open working-time violations are read from TeamCraft; the window used to show zero.
- Command palette (Ctrl+K), snapshot history, Markdown and CSV export.
- The window follows the English / Deutsch switch.
- MCP server: the protocol version is negotiated with the client instead of being hardcoded, so clients on an older protocol can connect.
- Window: eleven skins, a tabbed Help Center, and a chat dock (Ctrl+J) with its own model settings (craft-biz v0.3.7).
- Uses the shared craft bus folder, so events from the other crafts arrive.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `helmcraft-0.2.0-setup.exe`: installer for your user account, no admin rights needed.
- `helmcraft-app.exe`: the desktop window.
- `helmcraft.exe`: command line and MCP server.
- `helmcraft-v0.2.0.mcpb`: extension for Claude Desktop.
- `helmcraft-0.2.0-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
