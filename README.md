# SpendCraft 💳

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Full `egui` screenshots, demo videos, and interactive walkthroughs are currently under construction.

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

**Local-first sovereign expense claims, Austrian statutory travel allowances (§26 EStG), and SEPA reimbursement engine.**

Part of the Sovereign Back-Office Suite replacing SaaS spend with zero-cloud-dependency, instant, offline-capable Rust native applications and companion dashboards.

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install spendcraft from github sandraschi.**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

## Features

- **Austrian Statutory Travel Allowance Engine (§26 EStG)**:
  - **Fahrtenbuch (Audit-Compliant Logbook)**: Complete departure/arrival tracking, origin/destination routes, vehicle classes priced by trip day (since 1 July 2025: PKW €0.50/km, Bicycle €0.25/km, Motorcycle €0.25/km; 2024 and early-2025 trips keep their own rates), and statutory passenger surcharges (*Mitbeförderungszuschlag* +€0.15/km since 2025).
  - **Tagesdiäten (Domestic & BMF Foreign Per Diems)**:
    - Domestic (AT): €30.00 full day above 11 hours, €2.50 per started hour for trips over 3 hours, €15 off per free lunch or dinner (2024 trips: €26.40 / €2.20 / €13.20).
    - Foreign (Austrian day rates for a trip abroad): the full table the Austrian chamber of commerce publishes, 173 rows as of 1 January 2026, including city and border rows (for example DE €35.30, CH €36.80, IT €35.80, GB €36.80, London €41.40, CZ €31.00, HU €26.60, US €52.30). One twelfth per started hour above 3 hours, the full rate above 11. One meal paid by the employer changes nothing; lunch and dinner both paid leave one third. A country without a row is refused, not paid at the domestic rate. The foreign table is not dated by trip day, and a collective agreement may grant other amounts.
  - **United Kingdom, own mileage table** (`uk-amap-2026`, from 6 April 2026): car or van 55p per mile for the first 10,000 business miles in the tax year, then 25p. Motorcycle 24p. Bicycle 20p. Passenger 5p per mile in a car or van. `spendcraft calc-uk`.
  - **United States, own business mileage table** (`us-irs-mileage-2026`): 72.5 cents per mile through 30 June 2026, 76 cents from 1 July 2026. `spendcraft calc-us <miles> <YYYY-MM-DD>`.
- **Austrian VAT / UStG Compliance**:
  - Input VAT split: `U20` (20%), `U10` (10%), `U13` (13%), `NONE` (0% / exempt).
  - Automatic *Kleinbetragsrechnung* verification (§11 Abs 6 UStG < €400).
- **ISO 20022 SEPA Credit Transfer (`pain.001.001.03`)**: Generates compliant XML reimbursement batch payment orders directly importable into George (Erste Bank), ELBA (Raiffeisen), or Bank Austria.
- **Event Bus Integration**: Consumes `travel.logged` from `teamcraft`, emits `expense.approved` and `reimbursement.batched` to `buchcraft` (EKR Class 7) and `billcraft`.
- **Multi-Modal Interface**:
  - **L1 CLI**: Quick claim logging and command-line approval.
  - **L2 MCP**: Stdio FastMCP tools for AI agent orchestration.
  - **L3 Native Desktop Workstation**: High-performance executive desktop UI via `egui 0.37` and `craft-biz-ui` design system.
  - **Webapp Companion Addon**: Modern React + Vite + Tailwind dashboard running on fleet ports 11262 (Frontend) / 11263 (Backend).

## Architecture

- `crates/spendcraft-store`: SQLite database layer (`expense_claims`, `trips`, `reimbursement_batches`).
- `crates/spendcraft-core`: Austrian §26 EStG calculation engine, SEPA pain.001 XML generator, bus handler.
- `crates/spendcraft-mcp`: Stdio JSON-RPC FastMCP server & CLI binary (`spendcraft`).
- `crates/spendcraft-app`: Native executive desktop GUI executable (`spendcraft-app`) using `craft-biz-ui`.
- `webapp/`: Companion browser dashboard (React, Vite, Tailwind CSS, Lucide icons) on port 11262.

## Quick Start

```powershell
# Run smoke tests

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Full `egui` screenshots, demo videos, and interactive walkthroughs are currently under construction.
.\start.ps1 -Smoke

# Launch native desktop app

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Full `egui` screenshots, demo videos, and interactive walkthroughs are currently under construction.
.\start.ps1

# Launch webapp companion

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Full `egui` screenshots, demo videos, and interactive walkthroughs are currently under construction.
cd webapp; .\start.ps1

# Run MCP server on stdio

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Full `egui` screenshots, demo videos, and interactive walkthroughs are currently under construction.
.\start.ps1 -Mcp
```

## Ports

- Frontend (Vite): `11262`
- Backend: `11263`

## License

MIT OR Apache-2.0

## Product Requirements

- [Product Requirements Document (PRD)](docs/PRD.md) - plain-language overview (Part 1) and engineering specification (Part 2).
